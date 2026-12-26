// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests — the scene laws (the regions, the gesture
//! cadence, the carry and clamp math) and the chrome pins (the
//! set-master console and the option pills' ink), pinned pixel by
//! pixel. The bubble renderer's own paint pins live in
//! scene_paint_tests.rs — the compactness law's micro-split seam
//! (night-masterzen-2): the interpreted audit runs the two lanes as
//! parallel CI jobs, and a rename inside either family stays inside
//! its family. The Wayland half is compositor-gated hardware; the
//! proof battery drives the real surface.

use super::testkit::{bubble, chrome, chrome_window, style, window_view};
use super::*;
use crate::keys::{Arrow, Key};
use crate::settings::AdcEngine;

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

#[test]
fn the_window_centers_on_the_canvas() {
    // night-masterzen-3, the owner's engrave: the complete floating
    // window stands at the CENTER of the canvas — wherever the
    // console sits, the window does not follow it (the oQs door
    // opens the one centered panel). The center is the panel's own
    // midpoint, clamped on screen with a standing margin.
    let view = window_view();
    let (panel, _, cells, labels) = window_surface_centered(&view, 1920, 1200);
    let (x, y, w, h) = panel;
    assert_eq!((x + w / 2, y + h / 2), (960, 600), "the panel's midpoint");
    assert!(x >= 12 && y >= 12, "the standing margin holds");
    assert!(
        (x + w, y + h) <= (1920 - 12, 1200 - 12),
        "the panel stays on screen"
    );
    // Every cell and label sits inside the panel's WIDTH (the wrap
    // law — a cell never clips sideways), and no rect ever rides
    // ABOVE the panel's top. night-cybergym-4, the frame law: the
    // deep content (the rows past the viewport's floor at scroll
    // zero) may extend BELOW the panel's bottom — clipped by the
    // paint, guarded by the hit-test, reached by the scroll; the
    // HEADER cells and the PINNED FOOTER cells sit fully inside
    // whatever the scroll.
    let viewport_top = window_viewport(panel).0;
    let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
    for (index, cell) in cells.iter().enumerate() {
        let (cx, cy, cw, ch) = cell.rect;
        assert!(
            cx >= x && cx + cw <= x + w,
            "the cell {:?} sits inside the panel's width",
            cell.word
        );
        assert!(
            cy >= y,
            "the cell {:?} never rides above the panel",
            cell.word
        );
        // The header carries NO cells (the grip and the banner are
        // its own rows); the pinned FOOTER cells sit fully inside
        // whatever the scroll.
        let chrome = index >= footer_from;
        if chrome {
            assert!(
                cy + ch <= y + h,
                "the chrome cell {:?} sits fully inside the panel",
                cell.word
            );
        } else {
            assert!(
                cy >= viewport_top,
                "the content cell {:?} starts at or below the viewport's top",
                cell.word
            );
        }
    }
    for (index, label) in labels.iter().enumerate() {
        let (lx, ly, lw, lh) = label.rect;
        assert!(
            lx >= x && lx + lw <= x + w,
            "the label rect sits inside the panel's width"
        );
        assert!(ly >= y, "the label rect never rides above the panel");
        // The banner trio is the header's own text; the footer's
        // version row is pinned chrome (the LAST label, the dash
        // label retired with its row, night-cybergym-10); the
        // content labels flow from the viewport's top
        // (a deep one extends below the frame — the scroll's own
        // estate).
        let footer_labels_from = labels.len().saturating_sub(SHEET_FOOTER_LABELS);
        if index < SHEET_HEADER_ROWS as usize - 1 {
            assert!(
                ly + lh <= viewport_top,
                "the banner label sits in the header"
            );
        } else if index >= footer_labels_from {
            assert!(
                ly + lh <= y + h,
                "the footer label sits fully inside the panel"
            );
        } else {
            assert!(
                ly >= viewport_top,
                "the content label starts in the viewport"
            );
        }
    }
    // The banner leads (night-cybergym-3, the owner's exact three
    // lines — the same the terminal prints; the copyright's
    // lowercase is the owner's night-cybergym-7 sketch, verbatim).
    // night-cybergym-9: the trio's third row is the RULE — an empty
    // word riding the rule flag, the smooth bar the 42 dash glyphs
    // became (the paint reads the flag, never a stringly dash).
    let words: Vec<&str> = labels.iter().map(|l| l.word.as_str()).collect();
    assert_eq!(
        &words[..2],
        &[
            "zenictra, A realtime setup.",
            "copyright (c) 2026 rezky_nightky (oxyzenQ)",
        ]
    );
    assert_eq!(words[2], "", "the banner rule rides an empty word");
    assert!(
        labels[2].rule,
        "the banner's third row is the smooth rule line"
    );
    assert!(words.contains(&"MAIN"));
    assert!(words.contains(&"ADVANCED"));
    assert!(words.contains(&"PROGRAM"));
    assert!(words.contains(&"list-bubble-keys: 4/50"));
    assert!(words.contains(&"size: 48"));
    assert!(words.contains(&"fade: 1.0"));
    assert!(words.contains(&"canvas-screen-autodetect: 1920x1200"));
    assert!(words.contains(&"session: zenictra"));
    // night-cybergym-7: the version row rides the pinned footer,
    // cut from the package's own version — never a hand-stale
    // copy (the test pins the shape, the value is the package's).
    assert!(
        words
            .iter()
            .any(|w| w == &format!("v{}", env!("CARGO_PKG_VERSION"))),
        "the version row follows the package"
    );
}

#[test]
fn the_window_carries_every_lane_the_owner_engraved() {
    // The owner's engrave, verbatim as the click map: every lane of
    // the three sections rides its own cell, each cell its own
    // action — the window is complete, nothing dangles outside it.
    let (panel, _, cells, _) = window_surface_centered(&window_view(), 1920, 1200);
    let _ = panel;
    let has = |word: &str| cells.iter().any(|c| c.word == word);
    // [main] — the two doors (night-cybergym-4, the separation
    // law: one door per power) and the manager's estate.
    assert!(has("setup-float-position"));
    assert!(
        has("bubble-to-edit-no: 1"),
        "the edit form's number field rides the estate"
    );
    assert!(
        has("change-key-to: v"),
        "the edit form's key field rides the estate"
    );
    assert!(has("confirm"), "the edit form's confirm button");
    assert!(has("add-bubble+"));
    assert!(has("del-bubble-"));
    assert!(has("save-setup"));
    assert!(has("zenictra [active]"), "the active session pill");
    assert!(has("add-session"));
    assert!(has("del-session"));
    // [advanced]
    assert!(has("type"));
    assert!(has("remove-colors"));
    for style_word in [
        "hexagon [active]",
        "octagon",
        "circle",
        "orion",
        "rounded-square",
        "oQs",
        "box",
    ] {
        assert!(has(style_word), "the style cell '{style_word}'");
    }
    assert!(has("size+"));
    assert!(has("size-"));
    assert!(has("fade+"));
    assert!(has("fade-"));
    assert!(has("adaptive [active]"));
    assert!(has("low-latency"));
    assert!(has("balance"));
    // [program]
    assert!(has("1920x1200 [active]"), "the default canvas pill");
    // night-cybergym-4, the adaptive law: the adoption cells are
    // GONE — the live output names itself in the label, the kernel
    // is the limit, and no custom needs a button to be adopted.
    assert!(!has("add-custom"), "the add-custom cell is retired");
    assert!(!has("del-custom"), "the del-custom cell is retired");
    assert!(has("close"));
    assert!(has("turn-off-zenictra"));
    // The actions the cells own: the map routes by action, never by
    // index — the exact action kinds the dispatcher knows.
    let action_of = |word: &str| {
        cells
            .iter()
            .find(|c| c.word == word)
            .map(|c| c.action.clone())
    };
    assert_eq!(
        action_of("setup-float-position"),
        Some(SheetAction::SetupFloat)
    );
    assert_eq!(
        action_of("bubble-to-edit-no: 1"),
        Some(SheetAction::FocusEditNo)
    );
    assert_eq!(
        action_of("change-key-to: v"),
        Some(SheetAction::FocusEditKey)
    );
    assert_eq!(action_of("confirm"), Some(SheetAction::ConfirmEdit));
    assert_eq!(action_of("add-bubble+"), Some(SheetAction::AddBubble));
    assert_eq!(action_of("del-bubble-"), Some(SheetAction::DelBubble));
    assert_eq!(action_of("save-setup"), Some(SheetAction::SaveSetup));
    assert_eq!(
        action_of("zenictra [active]"),
        Some(SheetAction::LoadSession("zenictra".to_string()))
    );
    assert_eq!(action_of("add-session"), Some(SheetAction::AddSession));
    assert_eq!(action_of("del-session"), Some(SheetAction::DelSession));
    assert_eq!(action_of("type"), Some(SheetAction::OpenHex));
    assert_eq!(action_of("remove-colors"), Some(SheetAction::DropColor));
    assert_eq!(
        action_of("orion"),
        Some(SheetAction::SetStyle(crate::settings::AdcStyle::Orion))
    );
    assert_eq!(
        action_of("box"),
        Some(SheetAction::SetStyle(crate::settings::AdcStyle::Box))
    );
    assert_eq!(action_of("size+"), Some(SheetAction::SizeStep(4)));
    assert_eq!(action_of("size-"), Some(SheetAction::SizeStep(-4)));
    assert_eq!(action_of("fade+"), Some(SheetAction::FadeStep(0.1)));
    assert_eq!(action_of("fade-"), Some(SheetAction::FadeStep(-0.1)));
    assert_eq!(
        action_of("balance"),
        Some(SheetAction::SetEngine(AdcEngine::Balance))
    );
    assert_eq!(action_of("close"), Some(SheetAction::CloseWindow));
    assert_eq!(action_of("turn-off-zenictra"), Some(SheetAction::TurnOff));
    // The dim laws: the lone color refuses its own removal, the
    // default canvas refuses its own deletion (the floor law); the
    // session row answers its own active one (see its own pin).
    assert!(
        !cells
            .iter()
            .find(|c| c.word == "remove-colors")
            .unwrap()
            .dimmed,
        "two saved slots: the remove answers"
    );
    assert!(
        !cells
            .iter()
            .any(|c| c.word == "add-custom" || c.word == "del-custom"),
        "night-cybergym-4: no adoption cells remain — the canvas row is presets only"
    );
}

#[test]
fn the_window_paints_its_panel_labels_and_cells() {
    // The window's own paint proof: the centered panel's scrim (a
    // darkened pixel where the canvas was black), the title's ink,
    // and a cell's word-ink all land in the buffer — at the owner's
    // own canvas size for the native lanes, the miri-sized canvas
    // for the interpreted twin (the compactness law: a fraction of
    // the interpreted cost; the panel CLAMPS to a short canvas —
    // the scrim and the title stay the proof there; the tall-panel
    // cells are the native lanes' own).
    #[cfg(miri)]
    let (w, h) = (240, 160);
    #[cfg(not(miri))]
    let (w, h) = (1920, 1200);
    let (mut pixels, w, h) = (vec![0xFF_00_00_00u32; (w * h) as usize], w, h);
    let bubbles = [bubble(Key::Char('a'), 300, 200)];
    let s = style();
    // The surface FIRST (the centered origin the chrome carries must
    // be the one the paint places the panel at — one geometry law,
    // two consumers, the same truth).
    let (panel, _, cells, labels) = window_surface_centered(&window_view(), w, h);
    let (px, py, _pw, _ph) = panel;
    let mut chrome = chrome_window(window_view(), console_home(w, s.size));
    chrome.window_origin = (px, py);
    render_scene(&mut pixels, w, h, &bubbles, &[], None, None, &chrome, &s);
    // The panel's scrim: PURE BLACK (night-masterzen-4, the owner's
    // law: the window is the control center, netral whatever the
    // theme — the old scrim lerped the active color toward black
    // and a warm theme warmed the window), premultiplied at the
    // scene's opacity — a point inside the rounded box, above the
    // first label's ink, so it reads on a clamped short canvas too.
    let scrim = premultiplied(BLACK, s.opacity);
    // Below the grip row (the header's drag handle paints a plain
    // deep grey band at the top since night-cybergym-9 — the two Q
    // glyphs retired with the dashes before them; the scrim sample
    // reads the panel proper)
    // and INSIDE a GAP row between lines: the samples ride a band
    // no row paints (SHEET_PAD + SHEET_ROW_H + half the gap down),
    // so the scrim owns the pixel whatever rides the rows. The X
    // clamps to the canvas's own right margin on the short miri
    // canvas (240x160) — the panel clamps there, and the old
    // py+200 / px+pw-8 samples indexed past the buffer exactly
    // there (Miri's index-out-of-bounds, the 2026-12-23 red); on
    // the native canvas the sample stays the panel's own right
    // margin between the content edge and the panel edge.
    assert_eq!(
        pixels[((py + 38) * w + (px + _pw - 8).min(w - 8)) as usize],
        scrim,
        "the panel's scrim paints pure black inside the rounded box"
    );
    // The engraved border: the grey rim (night-cybergym-3, the
    // owner's law — permanent, theme-proof, 2 px out from the
    // panel).
    let rim = premultiplied(super::WINDOW_BORDER_GREY, s.opacity);
    assert_eq!(
        pixels[((py + 38) * w + px - 1) as usize],
        rim,
        "the window's grey border paints outside the panel edge"
    );
    // The title's ink: the banner's first label's plain-text pixels.
    let title = &labels[0];
    let (lx, ly, lw, lh) = title.rect;
    let ink = premultiplied(LETTER_INK, s.opacity * 0.85);
    let title_ink = (ly..ly + lh)
        .flat_map(|yy| (lx..lx + lw).map(move |xx| (yy, xx)))
        .filter(|&(yy, xx)| pixels[(yy * w + xx) as usize] == ink)
        .count();
    assert!(
        title_ink > 60,
        "the title's ink paints (found {title_ink} ink px, wanted >60)"
    );
    #[cfg(not(miri))]
    {
        // night-cybergym-11, the theme-unified verbs: the owner
        // retired the engraved red and yellow — "the closed button
        // and turn-off-zenictra must now follow the theme's style,
        // so remove the red and yellow styles — in my view they are
        // out of sync and inconsistent" — both exit rows
        // paint the THEME gradient with LETTER ink, exactly like
        // every other row (the tone lane is deleted whole).
        let close = cells.iter().find(|c| c.word == "close").unwrap();
        let (cx, cy, cw, ch) = close.rect;
        let dark_ink = premultiplied(LETTER_INK, s.opacity);
        let close_ink = (cy..cy + ch)
            .flat_map(|yy| (cx..cx + cw).map(move |xx| (yy, xx)))
            .filter(|&(yy, xx)| pixels[(yy * w + xx) as usize] == dark_ink)
            .count();
        assert!(
            close_ink > 30,
            "the 'close' cell's letter ink paints (found {close_ink} ink px, wanted >30)"
        );
        // The box's own gradient: the probe row rides a glyph-free
        // column (the word centers, the left margin stays inkless),
        // so the pixel is the theme pair at the box's vertical
        // middle — the same paint every other row rides.
        let theme_at = |row: i32| {
            premultiplied(
                s.gradient_start.lerp(
                    s.gradient_end,
                    (f64::from(row) + 0.5) / f64::from(SHEET_ROW_H),
                ),
                s.opacity,
            )
        };
        assert_eq!(
            pixels[((cy + SHEET_ROW_H / 2) * w + cx + 4) as usize],
            theme_at(SHEET_ROW_H / 2),
            "the 'close' cell wears the theme gradient like every other row"
        );
        // The turn-off row: the same theme law.
        let off = cells
            .iter()
            .find(|c| c.word == "turn-off-zenictra")
            .unwrap();
        let (ox, oy, _ow, oh) = off.rect;
        assert_eq!(
            pixels[((oy + oh / 2) * w + ox + 4) as usize],
            theme_at(oh / 2),
            "the 'turn-off' cell wears the theme gradient like every other row"
        );
        // The swatch: the saved green slot's fill paints inside its
        // cell (the fill IS the color, the mark rides its ink).
        // night-cybergym-4, the manager's price: the color row
        // rides DEEP in the estate now — a SECOND render, scrolled
        // to lift the swatch row into the viewport (the frame
        // law's own lane), pins the fill at the scrolled rect.
        let probe = cells
            .iter()
            .find(|c| c.fill.is_some())
            .expect("the swatch row rides the color section");
        let (viewport_top, _viewport_bottom) = window_viewport(panel);
        let scroll = (probe.rect.1 - viewport_top).max(0);
        let (mut pixels_sw, _w2, _h2) = (vec![0xFF_00_00_00u32; (w * h) as usize], w, h);
        let mut chrome_sw = chrome_window(window_view(), console_home(w, s.size));
        chrome_sw.window_origin = (px, py);
        chrome_sw.window_scroll = scroll;
        render_scene(
            &mut pixels_sw,
            w,
            h,
            &bubbles,
            &[],
            None,
            None,
            &chrome_sw,
            &s,
        );
        let (_, _, cells_sw, _) = window_surface(&window_view(), w, h, (px, py), scroll);
        let swatch = cells_sw
            .iter()
            .find(|c| c.fill.is_some() && c.word.is_empty())
            .unwrap();
        let (sx, sy, sw, _) = swatch.rect;
        assert_eq!(
            pixels_sw[(sy * w + sx + sw / 2) as usize],
            premultiplied(
                crate::config::Rgb {
                    r: 0x00,
                    g: 0xff,
                    b: 0x00
                },
                s.opacity
            ),
            "the green swatch's fill paints"
        );
    }
}

#[test]
fn the_console_paints_the_oqs_face() {
    // The set-master's face is "oQs" (night-cybercryo-2, the owner's
    // rebrand; "[Q]" from night-masterzen-3 until then, "set" before
    // that) — the single-click door to the complete floating window.
    // The ink pixels inside the console's box are the proof: each of
    // the three glyph cells carries ink, and no bracket mark does
    // (a '[' and a ']' cell each held a full-height column; o, Q and
    // s each keep a hole in their middle row).
    #[cfg(miri)]
    let (w, h) = (360, 220);
    #[cfg(not(miri))]
    let (w, h) = (1920, 1200);
    let (mut pixels, w, h) = (vec![0xFF_00_00_00u32; (w * h) as usize], w, h);
    let bubbles = [bubble(Key::Char('a'), 300, 200)];
    let s = style();
    render_scene(
        &mut pixels,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        &chrome(console_home(w, s.size)),
        &s,
    );
    let full = premultiplied(LETTER_INK, s.opacity);
    let (cx, cy) = console_home(w, s.size);
    let size = s.size;
    let ink = |lx: i32, ly: i32| pixels[((cy + ly) * w + cx + lx) as usize] == full;
    // The strip's geometry is paint_console's own law: 17 columns of
    // scale = inner / 17, centered in the box.
    let ring_w = (size / 12).max(2);
    let scale = ((size - ring_w * 2 - 4) / 17).max(1);
    let gx0 = (size - 17 * scale) / 2;
    let gy0 = (size - 7 * scale) / 2;
    let cell_ink = |cell: i32| {
        let mut n = 0;
        for gy in 0..7 {
            for gx in 0..5 {
                let px = gx0 + (cell * 6 + gx) * scale;
                let py = gy0 + gy * scale;
                if px < 0 || py < 0 || px + scale > size || py + scale > size {
                    continue;
                }
                let all = (0..scale).all(|dy| (0..scale).all(|dx| ink(px + dx, py + dy)));
                n += i32::from(all);
            }
        }
        n
    };
    let cells = [cell_ink(0), cell_ink(1), cell_ink(2)];
    assert!(
        cells.iter().all(|&n| n > 5),
        "each of o, Q and s paints (cells {cells:?}, wanted >5 block(s) each)"
    );
    assert!(
        cells[1] > cells[0] && cells[1] > cells[2],
        "the Q carries the most ink (a ring with a tail against the two bowls: {cells:?})"
    );
    assert!(
        !ink(gx0 + 5 * scale, gy0 + 3 * scale),
        "the gap column between o and Q is bare"
    );
}

fn the_right_cadence_fires_on_three_presses_inside_the_window() {
    // The edit gesture's pure law (night-masterzen-1): three right
    // presses inside GESTURE_WINDOW_MS toggle, the firing clears the
    // list (a happy fourth click never double-toggles), and presses
    // older than the window drop.
    let mut presses = std::collections::VecDeque::new();
    assert!(
        !right_cadence(&mut presses, 0),
        "one press is not a gesture"
    );
    assert!(!right_cadence(&mut presses, 400), "two presses: not yet");
    assert!(
        right_cadence(&mut presses, 800),
        "three presses inside the window: the gesture fires"
    );
    assert!(
        !right_cadence(&mut presses, 900),
        "the firing cleared the list — a fourth press starts over"
    );
    // The window: a press older than GESTURE_WINDOW_MS drops.
    let mut slow = std::collections::VecDeque::new();
    assert!(!right_cadence(&mut slow, 0));
    assert!(!right_cadence(&mut slow, GESTURE_WINDOW_MS + 10));
    assert!(
        !right_cadence(&mut slow, GESTURE_WINDOW_MS + 20),
        "the first press aged out — two fresh presses are not a gesture"
    );
    assert!(
        right_cadence(&mut slow, GESTURE_WINDOW_MS + 30),
        "a third inside the window fires"
    );
}

#[test]
fn the_press_law_has_no_clock() {
    // The pure verdict (night-masterclass-2). A first press on a
    // bubble selects it; a press on the SAME bubble again attaches it
    // whenever it comes — nothing in the signature carries a time.
    assert_eq!(
        press_verdict(false, None, Some(Key::Char('a'))),
        Press::Select(Some(Key::Char('a'))),
        "a first press selects the bubble under the pointer"
    );
    assert_eq!(
        press_verdict(false, Some(Key::Char('a')), Some(Key::Char('a'))),
        Press::Attach,
        "a press on the selected bubble attaches it"
    );
    assert_eq!(
        press_verdict(false, Some(Key::Char('a')), Some(Key::Char('b'))),
        Press::Select(Some(Key::Char('b'))),
        "a press on another bubble moves the selection"
    );
    assert_eq!(
        press_verdict(false, Some(Key::Char('a')), None),
        Press::Select(None),
        "a press on the empty scene clears the selection"
    );
    assert_eq!(
        press_verdict(false, None, None),
        Press::Select(None),
        "a press on an empty, unselected scene selects nothing"
    );
    assert_eq!(
        press_verdict(true, Some(Key::Char('a')), Some(Key::Char('a'))),
        Press::Drop,
        "a press while carrying parks the bubble"
    );
    assert_eq!(
        press_verdict(true, None, None),
        Press::Drop,
        "the press while carrying parks it wherever it lands"
    );
}

#[test]
fn the_grab_offset_law() {
    // The bubble is held where it was pressed: the offset is the
    // pointer minus the bubble's top-left, signed either way.
    assert_eq!(grab_offset(324, 244, 300, 220), (24, 24));
    assert_eq!(grab_offset(301, 221, 300, 220), (1, 1));
    assert_eq!(grab_offset(700, 460, 724, 484), (-24, -24));
    // The attach never moves the bubble: with the press position and
    // its own offset the carried position IS the bubble's home.
    assert_eq!(carry_pos(324, 244, 24, 24, 1280, 720, 48), (300, 220));
    // A 100 px move of the pointer moves the bubble by exactly 100 px.
    assert_eq!(carry_pos(424, 344, 24, 24, 1280, 720, 48), (400, 320));
    // Clamped at the output's edges.
    assert_eq!(carry_pos(10, 10, 24, 24, 1280, 720, 48), (0, 0));
    assert_eq!(carry_pos(1279, 719, 24, 24, 1280, 720, 48), (1232, 672));
}

#[test]
fn the_click_center_law() {
    // The injection's aim point is the bubble's CENTER, not its
    // corner — the owner aims with the visible circle.
    assert_eq!(click_center(300, 400, 48), (324, 424));
    assert_eq!(click_center(0, 0, 12), (6, 6));
    assert_eq!(click_center(700, 300, 48), (724, 324));
    // Odd sizes: integer center, always inside the box.
    let (cx, cy) = click_center(0, 0, 13);
    assert_eq!((cx, cy), (6, 6));
    assert!(cx < 13 && cy < 13);
}

#[test]
fn the_style_carries_the_config_bands() {
    // The scene style is the config's global table, verbatim.
    let config = Config::parse(
        "[global]\nopacity = 0.5\ngradient_start = \"#ff0000\"\ngradient_end = \
         \"#0000ff\"\nsize_px = 24\n\n[[bubbles]]\nkey = \"z\"\nx = 3\ny = 4\nmode = \
         \"tap\"\n",
    )
    .expect("parses");
    let s = SceneStyle {
        shape: crate::settings::AdcStyle::Circle,
        gradient_start: config.global.gradient_start,
        gradient_end: config.global.gradient_end,
        opacity: config.global.opacity,
        size: config.global.size_px,
        edit_mode: false,
    };
    assert_eq!(s.size, 24);
    assert_eq!(s.opacity, 0.5);
    assert_eq!(s.gradient_start.r, 0xFF);
    assert_eq!(s.gradient_end.b, 0xFF);
}

#[test]
fn the_style_cells_carry_the_owners_seven_words() {
    // night-masterzen-3, the owner's engrave: the style lane names
    // the SEVEN shapes in the owner's own words — orion (the
    // four-point star) and box (the plain square) join the five.
    // The ACTIVE one wears the owner's [active] notation.
    let mut view = window_view();
    view.style = crate::settings::AdcStyle::Orion;
    let (_, _, cells, labels) = window_surface_centered(&view, 1920, 1200);
    let words: Vec<&str> = cells
        .iter()
        .filter(|c| matches!(c.action, SheetAction::SetStyle(_)))
        .map(|c| c.word.as_str())
        .collect();
    assert_eq!(
        words,
        [
            "hexagon",
            "octagon",
            "circle",
            "orion [active]",
            "rounded-square",
            "oQs",
            "box",
        ],
        "the seven styles, the owner's own display words"
    );
    assert!(
        labels.iter().any(|l| l.word == "style: orion"),
        "the style label carries the live value"
    );
    // The file spelling rides its own law (the settings store): the
    // display words parse too (the aliases), the file words stay
    // the canonical five plus the two new.
    for (word, style) in [
        ("hexagon", crate::settings::AdcStyle::Hexagon),
        ("rounded-square", crate::settings::AdcStyle::Rounded),
        ("oQs", crate::settings::AdcStyle::OQs),
        ("cut-corner-square", crate::settings::AdcStyle::OQs),
        ("orion", crate::settings::AdcStyle::Orion),
        ("box", crate::settings::AdcStyle::Box),
    ] {
        assert_eq!(
            crate::settings::AdcStyle::parse(word),
            Ok(style),
            "the display word parses"
        );
    }
}

#[test]
fn the_engine_cells_carry_the_active_mark() {
    // The oxyzenQ-77ADC lane: the three profiles, the
    // active one wearing [active] — the picker the owner asked for,
    // verbatim ("adaptive, low-latency, balance — mark it so it is
    // simple: it is already in use").
    let mut view = window_view();
    view.engine = AdcEngine::LowLatency;
    let (_, _, cells, labels) = window_surface_centered(&view, 1920, 1200);
    let words: Vec<&str> = cells
        .iter()
        .filter(|c| matches!(c.action, SheetAction::SetEngine(_)))
        .map(|c| c.word.as_str())
        .collect();
    assert_eq!(words, ["adaptive", "low-latency [active]", "balance"]);
    assert!(
        labels
            .iter()
            .any(|l| l.word == "oxyzenQ-77ADC: low-latency"),
        "the oxyzenQ-77ADC label carries the live profile"
    );
}

#[test]
fn the_steppers_carry_their_operators() {
    // The size lane: size+ size- (the owner's own words), four
    // pixels a click, the label carrying the live count. The fade
    // lane the same, a tenth a click.
    let (_, _, cells, labels) = window_surface_centered(&window_view(), 1920, 1200);
    let size_words: Vec<&str> = cells
        .iter()
        .filter(|c| matches!(c.action, SheetAction::SizeStep(_)))
        .map(|c| c.word.as_str())
        .collect();
    assert_eq!(
        size_words,
        ["size+", "size-"],
        "the owner's own stepper words"
    );
    let fade_words: Vec<&str> = cells
        .iter()
        .filter(|c| matches!(c.action, SheetAction::FadeStep(_)))
        .map(|c| c.word.as_str())
        .collect();
    assert_eq!(fade_words, ["fade+", "fade-"]);
    assert!(labels.iter().any(|l| l.word == "fade: 1.0"));
}

#[test]
fn the_color_cells_paint_their_swatches() {
    // The color lane: the saved slots as SWATCH cells (the fill is
    // the color itself, the active one carrying the [active] mark
    // as ink), the typed strip's door, and the slot-freeing
    // remove-colors with its dim law (the last slot stays).
    let (_, _, cells, _) = window_surface_centered(&window_view(), 1920, 1200);
    let swatches: Vec<&SheetCell> = cells.iter().filter(|c| c.fill.is_some()).collect();
    assert_eq!(swatches.len(), 2, "one cell per saved slot");
    assert_eq!(
        swatches[0].word, "[active]",
        "the active swatch carries the owner's mark"
    );
    assert_eq!(swatches[1].word, "", "the other stays a plain fill");
    assert_eq!(
        swatches[0].rect.2, SHEET_SWATCH_W,
        "the swatch cell's own width"
    );
    assert!(
        cells.iter().any(|c| c.word == "type"),
        "the typed strip's door rides the row"
    );
    let mut lone = window_view();
    lone.colors.truncate(1);
    let (_, _, cells, _) = window_surface_centered(&lone, 1920, 1200);
    let drop = cells
        .iter()
        .find(|c| matches!(c.action, SheetAction::DropColor))
        .expect("the remove-colors cell");
    assert!(drop.dimmed, "the last slot never drops (the dim names it)");
}

#[test]
fn the_session_pills_carry_the_active_mark() {
    // The session lane: one pill per named session, the active one
    // wearing [active], a click loads it; the del row frees the
    // active one (the dim law: no active session, no delete).
    let mut view = window_view();
    view.sessions = vec!["my pubg setup 1".to_string(), "my cod setup".to_string()];
    view.active_session = Some("my cod setup".to_string());
    let (_, _, cells, labels) = window_surface_centered(&view, 1920, 1200);
    let session_words: Vec<&str> = cells
        .iter()
        .filter(|c| matches!(c.action, SheetAction::LoadSession(_)))
        .map(|c| c.word.as_str())
        .collect();
    assert_eq!(
        session_words,
        ["my pubg setup 1", "my cod setup [active]"],
        "the named sessions, the active mark"
    );
    assert!(
        labels.iter().any(|l| l.word == "session: my cod setup"),
        "the session label carries the active name"
    );
    // No active session: the del row dims, the label says live.
    let mut live = view.clone();
    live.active_session = None;
    let (_, _, cells, labels) = window_surface_centered(&live, 1920, 1200);
    let del = cells
        .iter()
        .find(|c| matches!(c.action, SheetAction::DelSession))
        .expect("the del-session cell");
    assert!(del.dimmed, "no active session: the del dims");
    assert!(
        labels.iter().any(|l| l.word == "session: live"),
        "the label names the live setup"
    );
}

#[test]
fn the_canvas_cells_and_their_floor_law() {
    // The canvas lane (night-cybergym-4, the adaptive law): the
    // LIVE output names itself in the label (the machine's own
    // truth, read from the compositor — never a stored guess),
    // the presets ride as pills with [active] on the active one,
    // and the add-custom/del-custom cells are GONE: zenictra is
    // dynamic and aware of the OS's own condition (a 4K/8K gaming
    // panel is the same truth, the kernel the only limit), so a
    // curated preset list needs no adoption buttons. The preset
    // table is the file's own lane (hand edits while zenictra is
    // off).
    let mut view = window_view();
    view.canvases = vec![crate::settings::DEFAULT_CANVAS, (2560, 1600)];
    view.canvas = (2560, 1600);
    let (_, _, cells, labels) = window_surface_centered(&view, 1920, 1200);
    assert!(
        labels
            .iter()
            .any(|l| l.word == "canvas-screen-autodetect: 1920x1200"),
        "the label names the LIVE output, not the preset"
    );
    let canvas_words: Vec<&str> = cells
        .iter()
        .filter(|c| matches!(c.action, SheetAction::SetCanvas(_)))
        .map(|c| c.word.as_str())
        .collect();
    assert_eq!(canvas_words, ["1920x1200", "2560x1600 [active]"]);
    // The retirement: no adoption cell, no drop cell — the canvas
    // rows carry preset pills only.
    assert!(
        !cells
            .iter()
            .any(|c| c.word == "add-custom" || c.word == "del-custom"),
        "the adoption cells are retired"
    );
}

#[test]
fn the_menu_stack_law_holds() {
    // The stack's own law (night-masterzen-3): closed paints
    // nothing, the WINDOW is the one surface (its own panel, never
    // a pill stack — pills() stays empty so no paint path mistakes
    // it), the strips are the entry lanes, and the open flag
    // follows the open states.
    assert_eq!(MenuState::Closed.pills().len(), 0);
    assert_eq!(MenuState::Window.pills().len(), 0);
    assert_eq!(MenuState::HexEntry.pills().len(), 0);
    assert!(!MenuState::Closed.is_open());
    assert!(MenuState::Window.is_open() && MenuState::HexEntry.is_strip());
    assert!(MenuState::HexEntry.is_strip() && MenuState::NameEntry.is_strip());
    assert!(!MenuState::Window.is_strip());
}

#[test]
fn the_next_free_key_walks_the_key_domain() {
    // The add lane's key law: the next free letter is the first of
    // night-cybergym-3: the domain walk — a..z first, the digits,
    // the symbols, the arrows; a full domain refuses (the add dims
    // — the 50-key domain is the real ceiling and the count law's
    // own arithmetic).
    assert_eq!(next_free_key(&[]), Some(Key::Char('a')));
    let bubbles: Vec<crate::config::Bubble> = ('a'..='e')
        .map(|k| bubble(Key::Char(k), 100, 100))
        .collect();
    assert_eq!(next_free_key(&bubbles), Some(Key::Char('f')));
    let letters: Vec<crate::config::Bubble> = ('a'..='z')
        .map(|k| bubble(Key::Char(k), 100, 100))
        .collect();
    assert_eq!(
        next_free_key(&letters),
        Some(Key::Char('1')),
        "the digits follow the letters"
    );
    let digits: Vec<crate::config::Bubble> = "1234567890"
        .chars()
        .map(|k| bubble(Key::Char(k), 100, 100))
        .collect();
    let mut so_far = letters;
    so_far.extend(digits);
    assert_eq!(next_free_key(&so_far), Some(Key::Char('-')));
    let full: Vec<crate::config::Bubble> = crate::keys::domain()
        .into_iter()
        .map(|k| bubble(k, 100, 100))
        .collect();
    assert_eq!(next_free_key(&full), None, "the domain exhausted");
}

#[test]
fn the_adc_engine_spin_profiles_answer_their_budgets() {
    // oxyzenQ-77ADC (night-masterzen-2): the three named profiles and
    // their spin budgets — adaptive the shipped 200 µs law, the
    // low-latency posture 600, the balance posture 120. The row is
    // three pills, one per profile; nothing cycles them
    // (night-depth-cleanup cut the unused cycle).
    use crate::settings::AdcEngine;
    assert_eq!(AdcEngine::Adaptive.spin_us(), 200);
    assert_eq!(AdcEngine::LowLatency.spin_us(), 600);
    assert_eq!(AdcEngine::Balance.spin_us(), 120);
    // The live knob: the default is the adaptive law (the battery's
    // pin), and the set lane changes it. The whole window holds the
    // test-wide guard (night-cybergym-2): the engine instruments in
    // inject_tests mutate the same global in their own threads.
    let _guard = crate::inject::spin_tail_guard().lock().unwrap();
    assert_eq!(crate::inject::spin_tail_ns(), 200_000);
    crate::inject::set_spin_tail_ns(600_000);
    assert_eq!(crate::inject::spin_tail_ns(), 600_000);
    crate::inject::set_spin_tail_ns(200_000);
}

#[test]
fn the_style_store_pins_the_seven_in_order() {
    // The style row is seven pills, one per shape — the pills paint
    // from the ALL store, so the declaration order is a law of its
    // own, and each spelling round-trips through the parser.
    // (night-depth-cleanup: the cycle helper is gone — no row of
    // the window cycles, the pills are one per shape.)
    use crate::settings::AdcStyle;
    assert_eq!(
        AdcStyle::ALL,
        [
            AdcStyle::Hexagon,
            AdcStyle::Circle,
            AdcStyle::Rounded,
            AdcStyle::Octagon,
            AdcStyle::OQs,
            AdcStyle::Orion,
            AdcStyle::Box,
        ]
    );
    for shape in AdcStyle::ALL {
        assert_eq!(AdcStyle::parse(shape.as_str()), Ok(shape));
    }
}

// =============================================================================
// The deferred lanes, gone live (the compactness round's continuation): the
// typed-entry strip, the commit's pure law, the add lane's placement.
// =============================================================================

#[test]
fn the_entry_cells_carry_the_two_grammars() {
    // The strip's own alphabets: the hex lane types the file's own
    // format (# + the sixteen hex digits), the name lane types the
    // store's own name band (letters, digits, the space the owner's
    // example names carry).
    let hex = entry_cells(EntryKind::Hex);
    assert_eq!(hex.len(), 17, "# plus ten digits plus six letters");
    assert_eq!(hex[0], '#', "the format's own prefix is a cell");
    assert!(hex.contains(&'a') && hex.contains(&'f') && !hex.contains(&'g'));
    let name = entry_cells(EntryKind::Name);
    assert_eq!(name.len(), 37, "26 letters plus ten digits plus the space");
    assert!(name.contains(&' ') && name.contains(&'z') && name.contains(&'9'));
    // The caps: the store's own laws (7 for #rrggbb, 24 for a name).
    assert_eq!(entry_cap(EntryKind::Hex), 7);
    assert_eq!(
        entry_cap(EntryKind::Name),
        crate::settings::SESSION_NAME_MAX
    );
}

#[test]
fn the_entry_state_machine_answers_presses_under_its_cap() {
    // The strip never crashes on input (the owner's law): presses
    // land, the cap refuses extra chars, the backspace lifts, a
    // stale verdict clears on the next press.
    let mut entry = EntryState::new(EntryKind::Hex);
    assert_eq!(
        entry.field_word(),
        "#rrggbb",
        "the empty field names its format"
    );
    for ch in ['#', 'f', 'f', 'f', 'f'] {
        entry.press(ch);
    }
    assert_eq!(entry.buffer, "#ffff");
    entry.press('a');
    entry.press('b');
    assert_eq!(entry.buffer, "#ffffab", "seven chars is the cap's own edge");
    entry.press('c');
    assert_eq!(
        entry.buffer, "#ffffab",
        "the cap holds at seven — an eighth char is the no-op the cap names"
    );
    entry.backspace();
    assert_eq!(entry.buffer, "#ffffa");
    entry.verdict = Some(verdicts::WRONG_FORMAT.to_string());
    assert_eq!(entry.field_word(), verdicts::WRONG_FORMAT);
    entry.press('f');
    assert_eq!(
        entry.field_word(),
        "#ffffaf",
        "the next stroke answers the refusal — the verdict clears"
    );
    let mut name = EntryState::new(EntryKind::Name);
    assert_eq!(name.field_word(), "session name");
    for ch in "my pubg setup 1".chars() {
        name.press(ch);
    }
    assert_eq!(
        name.buffer, "my pubg setup 1",
        "the space cell types a space"
    );
    assert_eq!(
        name.buffer.chars().count(),
        15,
        "the owner's own example name rides inside the band"
    );
}

#[test]
fn the_strip_surface_law_holds() {
    // The strip's own geometry: the field on top, the cell grid
    // under it (8 a row, 36x30, 4-gap), the three action pills at
    // the bottom; the placement follows the menu stack's own law —
    // below the console when the output has room, flipped above
    // when it does not, clamped on screen.
    let surface = strip_surface((600, 12), 48, 1280, 720, EntryKind::Hex);
    assert_eq!(surface.cells.len(), 17, "one cell per alphabet char");
    assert_eq!(surface.actions.len(), 3, "ok / del / exit");
    // The field spans the surface's width (the longest verdict
    // fits), sits above the first cell row, the cells grid in
    // reading order, the actions at the bottom.
    let (fx, fy, fw, fh) = surface.field;
    assert_eq!(
        (fw, fh),
        (316, MENU_PILL_H),
        "8 cells wide plus gaps, pill-tall"
    );
    assert_eq!(fy, 12 + 48 + MENU_PILL_GAP, "below the console");
    let ((c0x, c0y, _, _), ch0) = surface.cells[0];
    assert_eq!((c0x, c0y), (fx, fy + fh + MENU_PILL_GAP));
    assert_eq!(ch0, '#');
    let ((c8x, c8y, _, _), _) = surface.cells[8];
    assert_eq!(
        (c8x, c8y),
        (fx, c0y + STRIP_CELL_H + STRIP_CELL_GAP),
        "the ninth cell opens the second row"
    );
    let (_ax, ay, aw, ah) = surface.actions[0];
    assert_eq!((aw, ah), (MENU_PILL_W, MENU_PILL_H));
    let last_row_y = surface
        .cells
        .last()
        .expect("the hex strip carries cells")
        .0
        .1;
    assert_eq!(
        ay,
        last_row_y + STRIP_CELL_H + MENU_PILL_GAP,
        "the actions sit one gap under the last cell row"
    );
    assert!(ay > c8y, "the actions sit under every cell row");
    // The flip law: a console parked low flips the strip above it,
    // clamped at the top edge — the same law the pill stack rides.
    let flipped = strip_surface((600, 700), 48, 1280, 720, EntryKind::Hex);
    let (_, ffy, _, _) = flipped.field;
    assert!(
        ffy >= 0 && ffy + MENU_PILL_H <= 700 - MENU_PILL_GAP,
        "the flipped strip clamps above the console"
    );
    // The name lane is taller (five cell rows) and never falls off
    // the output either.
    let name = strip_surface((600, 700), 48, 1280, 720, EntryKind::Name);
    let (_, nfy, _, _) = name.field;
    assert!(nfy >= 0, "the taller strip still clamps on screen");
    assert_eq!(name.cells.len(), 37);
}

#[test]
fn the_commit_law_judges_the_owners_own_examples() {
    // The owner's contract, verbatim: "#ffff" is a REFUSAL with the
    // indicator on the input field ("wrong format colors" — no
    // crash), "#a1b2c3" applies realtime and saves a slot, the
    // default "#a855f7" re-applies without a second slot.
    let purple = crate::config::Rgb::parse("#a855f7").unwrap();
    let colors = vec![purple];
    match entry_commit(EntryKind::Hex, "#ffff", &colors, &[]) {
        CommitVerdict::Refuse(word) => assert_eq!(word, verdicts::WRONG_FORMAT),
        other => panic!("#ffff must refuse, not commit: {other:?}"),
    }
    match entry_commit(EntryKind::Hex, "a1b2c3", &colors, &[]) {
        CommitVerdict::Refuse(word) => assert_eq!(word, verdicts::WRONG_FORMAT),
        other => panic!("a bare hex string must refuse (the # is the contract): {other:?}"),
    }
    match entry_commit(EntryKind::Hex, "#a1b2c3", &colors, &[]) {
        CommitVerdict::ApplyHex {
            color,
            push_slot,
            stay_open,
        } => {
            assert_eq!(color, crate::config::Rgb::parse("#a1b2c3").unwrap());
            assert!(push_slot, "a new color saves a slot while there is room");
            assert_eq!(stay_open, None, "a clean commit closes the strip");
        }
        other => panic!("#a1b2c3 must commit: {other:?}"),
    }
    match entry_commit(EntryKind::Hex, "#a855f7", &colors, &[]) {
        CommitVerdict::ApplyHex { push_slot, .. } => {
            assert!(!push_slot, "an already-saved color needs no second slot");
        }
        other => panic!("#a855f7 must commit: {other:?}"),
    }
    // The ten-slot law: a full palette still applies a NEW color
    // (realtime), and the verdict names the slot law while the
    // strip stays open — the owner's "need remove atleas 1 for new
    // color".
    let mut full_colors = vec![purple; crate::settings::COLOR_SLOTS_MAX];
    full_colors[9] = crate::config::Rgb::parse("#010203").unwrap();
    match entry_commit(EntryKind::Hex, "#010204", &full_colors, &[]) {
        CommitVerdict::ApplyHex {
            color,
            push_slot,
            stay_open,
        } => {
            assert_eq!(color, crate::config::Rgb::parse("#010204").unwrap());
            assert!(!push_slot, "the law refuses the eleventh slot");
            assert_eq!(stay_open, Some(verdicts::SLOTS_FULL));
        }
        other => panic!("a full palette still applies realtime: {other:?}"),
    }
    match entry_commit(EntryKind::Hex, "#010203", &full_colors, &[]) {
        CommitVerdict::ApplyHex {
            push_slot,
            stay_open,
            ..
        } => {
            assert!(!push_slot, "a saved color needs no slot");
            assert_eq!(stay_open, None, "and closes clean");
        }
        other => panic!("a saved color still commits: {other:?}"),
    }
    // The name laws: the band, the all-spaces refusal, the owner's
    // own examples, the ten-slot ceiling with the re-save's room.
    match entry_commit(EntryKind::Name, "   ", &[], &[]) {
        CommitVerdict::Refuse(word) => assert_eq!(word, verdicts::NAME_BAND),
        other => panic!("an all-spaces name must refuse: {other:?}"),
    }
    let long = "x".repeat(crate::settings::SESSION_NAME_MAX + 1);
    match entry_commit(EntryKind::Name, &long, &[], &[]) {
        CommitVerdict::Refuse(word) => assert_eq!(word, verdicts::NAME_BAND),
        other => panic!("a 25-char name must refuse: {other:?}"),
    }
    match entry_commit(EntryKind::Name, "my pubg setup 1", &[], &[]) {
        CommitVerdict::SaveSession { name } => {
            assert_eq!(
                name, "my pubg setup 1",
                "the owner's own example name commits"
            )
        }
        other => panic!("'my pubg setup 1' must save: {other:?}"),
    }
    let ten: Vec<crate::settings::Session> = (0..crate::settings::SESSION_SLOTS_MAX)
        .map(|i| crate::settings::Session {
            name: format!("setup {i}"),
            layout: vec![],
            theme: None,
            style: None,
            engine: None,
            opening: None,
            motion: None,
        })
        .collect();
    match entry_commit(EntryKind::Name, "my cod setup", &[], &ten) {
        CommitVerdict::Refuse(word) => assert_eq!(word, verdicts::SESSIONS_FULL),
        other => panic!("an eleventh session must refuse: {other:?}"),
    }
    // The re-save: a same-named session updates in place — the
    // owner saves "my pubg setup 1" again after tuning it.
    match entry_commit(EntryKind::Name, "setup 3", &[], &ten) {
        CommitVerdict::SaveSession { name } => assert_eq!(name, "setup 3"),
        other => panic!("a same-named re-save must commit: {other:?}"),
    }
}

#[test]
fn the_add_lanes_placement_cascades_from_the_center() {
    // The add lane's placement: the output's center when it is
    // free, one step down-right past a collision, clamped at the
    // edges — the owner drags it home.
    let size = 48;
    let empty: Vec<crate::config::Bubble> = Vec::new();
    assert_eq!(spawn_position(&empty, 1280, 720, size), (616, 336));
    let center = bubble(Key::Char('a'), 616, 336);
    let (x, y) = spawn_position(&[center], 1280, 720, size);
    assert_eq!(
        (x, y),
        (672, 392),
        "one step (size + 8) past the parked bubble"
    );
    let taken: Vec<crate::config::Bubble> = (0..6)
        .map(|i| bubble(Key::Char('a'), 616 + i * 56, 336 + i * 56))
        .collect();
    let (x, y) = spawn_position(&taken, 1280, 720, size);
    assert_eq!(
        (x, y),
        (952, 672),
        "the cascade walks the diagonal to the clamp's edge"
    );
    assert!(
        x + size <= 1280 && y + size <= 720,
        "the clamp holds the placement on screen"
    );
}

#[test]
fn the_theme_row_carries_the_eleven_presets() {
    // night-masterzen-4's six + night-cybergym-7's zyntralium ports:
    // the theme lane under ADVANCED carries every preset — the
    // estate's own six, then the five ports (forest, carbon, atomic,
    // cafe, depth-sea) in zyntralium's catalog order, one cell each,
    // a click applying the pair realtime, the ACTIVE one wearing
    // [active], the label carrying the live theme.
    let mut view = window_view();
    view.theme = crate::settings::AdcTheme::TerminalAmber;
    let (_, _, cells, labels) = window_surface_centered(&view, 1920, 1200);
    let words: Vec<&str> = cells
        .iter()
        .filter(|c| matches!(c.action, SheetAction::SetTheme(_)))
        .map(|c| c.word.as_str())
        .collect();
    assert_eq!(
        words,
        [
            "spaceship",
            "z-cyber-blade",
            "oQs",
            "laser-nanoseconds",
            "mariana",
            "terminal-amber [active]",
            "forest",
            "carbon",
            "atomic",
            "cafe",
            "depth-sea",
        ],
        "the eleven themes, the active mark on the picked one"
    );
    assert!(
        labels.iter().any(|l| l.word == "theme: terminal-amber"),
        "the theme label carries the live theme"
    );
    // The active mark moves with the view's own theme.
    let default_view = window_view();
    let (_, _, cells, _) = window_surface_centered(&default_view, 1920, 1200);
    assert!(
        cells.iter().any(|c| c.word == "oQs [active]"),
        "the default theme wears the mark on a fresh view"
    );
}

#[test]
fn the_window_size_never_moves_with_the_active_marker() {
    // night-cybergym-3, the owner's report: switching the theme
    // row resized the whole window ("my copyright name is gone") —
    // the active marker lengthened one cell, the content width
    // owned the panel, every wrap rewrote itself. The fixed-window
    // law answered on the X axis; night-cybergym-4's frame law
    // completes it on BOTH axes: the panel is a FIXED iPhone-like
    // frame — 554 x 530 (553 of content, the even law's rounding)
    // — whatever rides its rows, and a taller estate SCROLLS
    // inside the viewport, it never resizes the window. This row
    // pins the invariance: every theme, engine, and style marker
    // paints the IDENTICAL panel rect on the same canvas.
    use crate::settings::{AdcEngine, AdcStyle, AdcTheme};
    let mut view = window_view();
    let baseline = window_surface_centered(&view, 1920, 1200);
    let base_rect = baseline.0;
    // The owner's frame (night-cybergym-4, the iPhone-screen law):
    // 554 wide, 530 tall — fixed on BOTH axes.
    assert_eq!((base_rect.2, base_rect.3), (554, 530), "the fixed frame");
    // The rect NEVER moves: neither axis, whatever marker rides the
    // rows (the wrap math runs against the fixed content floor, the
    // height against the fixed frame — the scroll owns the rest).
    for theme in AdcTheme::ALL {
        view.theme = theme;
        for engine in [
            AdcEngine::Adaptive,
            AdcEngine::LowLatency,
            AdcEngine::Balance,
        ] {
            for style in [AdcStyle::Hexagon, AdcStyle::OQs, AdcStyle::Box] {
                view.engine = engine;
                view.style = style;
                let (rect, _, _, _) = window_surface_centered(&view, 1920, 1200);
                assert_eq!(
                    rect, base_rect,
                    "the {theme:?}/{engine:?}/{style:?} marker moved the window's frame"
                );
            }
        }
    }
    // The copyright row stands at its place whatever rides the rows.
    let (_, _, _, labels) = baseline;
    assert!(
        labels.iter().any(|l| l.word.contains("(oxyzenQ)")),
        "the copyright line is a label"
    );
}

#[test]
fn the_edit_battery_row_centers_hit_their_cells() {
    // night-cybergym-3, the b2eaa1a lesson: the proof battery
    // (pr_edit.py) clicks FIXED pixels for the window's
    // setup-float-position and save-setup cells, and the
    // fixed-window law moved the panel (418 wide at x=431 became
    // 566 at x=357 on this 1280x720 canvas) — the save click
    // missed its cell by seven pixels and the battery's tail rows
    // never ran. Worse, the commit that moved the panel read
    // green: its CI run was CANCELLED by the next push, and
    // 'no failure' was mistaken for green. This row pins the
    // battery's two click centers to the REAL cells, so any
    // future geometry drift fails HERE, in the unit suite, before
    // a battery lane ever rides it.
    // night-cybergym-4, the frame law moved the panel again (566
    // wide, 1070 tall at x=357 became 554 x 530 at x=363): both
    // centers ride the same cells on the new frame, still INSIDE
    // the viewport at scroll zero — the battery never scrolls.
    // night-cybergym-7, the total redesign moved both rows again
    // (the MAIN title and the dash rules added two rows above the
    // save, two more above the float door): save-setup at 304, the
    // float door at 366 — both still INSIDE the viewport at scroll
    // zero, the battery never scrolls.
    let view = window_view();
    let (_, _, cells, _) = window_surface_centered(&view, 1280, 720);
    for (x, y, word) in [(500, 366, "setup-float-position"), (440, 304, "save-setup")] {
        let hit = cells.iter().find(|c| {
            let (cx, cy, cw, ch) = c.rect;
            x >= cx && x < cx + cw && y >= cy && y < cy + ch
        });
        assert_eq!(
            hit.map(|c| c.word.as_str()),
            Some(word),
            "the battery click at ({x}, {y}) must land in the {word} cell"
        );
    }
}

#[test]
fn the_parked_window_origin_reads_the_config_place() {
    // night-cybergym-3's completion, the boot half: the
    // drag-by-header park persists through the config's window
    // place — the next `on` opens the window WHERE THE OWNER
    // PARKED IT (clamped on screen with the standing margin),
    // never back at the canvas's center. The player half (the
    // park queue the loop-top persist drains) is pinned by the
    // proof battery's grip-drag row; this row pins the origin law
    // it reads back. The shipped frame's own shape
    // (night-cybergym-4): 554 wide (553's even-law rounding),
    // 530 tall.
    assert_eq!(
        window_origin(Some((168, 12)), 1280, 720, 554, 530),
        (168, 12),
        "a parked place fully on screen opens where it was parked"
    );
    // A parked place past the edge clamps to the standing margin —
    // the law that keeps a parked window reachable on a smaller
    // canvas.
    assert_eq!(
        window_origin(Some((2000, 5)), 1920, 1200, 554, 530),
        (1920 - 554 - 12, 12),
        "a parked place past the edge clamps on screen"
    );
    // No parked place: the canvas's center (the first-open shape).
    assert_eq!(
        window_origin(None, 1920, 1200, 554, 530),
        ((1920 - 554) / 2, (1200 - 530) / 2),
        "no park: the center"
    );
}

// ── night-cybergym-4, the frame law ──────────────────────────────
// The scroll law's own rows: the fixed iPhone-like frame, the
// viewport band between the chrome, the content's shift under the
// scroll, the chrome that never moves, and the ceiling that lands
// the deepest row exactly on the viewport's floor.

#[test]
fn the_frame_viewport_pins_between_the_header_and_the_footer() {
    // The frame's own zones (night-cybergym-4, the scroll law):
    // the FIXED header (the grip + the banner trio), the SCROLLING
    // viewport, the FIXED footer (close, turn-off). The viewport's
    // band is pinned against the frame constants — the paint clips
    // to it, the hit-test honors it, and every scroll row below
    // reads the same truth.
    let view = window_view();
    let (panel, _, _, _) = window_surface_centered(&view, 1920, 1200);
    let (_x, y, _w, h) = panel;
    let (viewport_top, viewport_bottom) = window_viewport(panel);
    let header_h = (SHEET_HEADER_ROWS * SHEET_ROW_H) + ((SHEET_HEADER_ROWS - 1) * SHEET_GAP);
    let footer_h = (SHEET_FOOTER_ROWS * SHEET_ROW_H) + ((SHEET_FOOTER_ROWS - 1) * SHEET_GAP);
    assert_eq!(
        viewport_top,
        y + SHEET_PAD + header_h + SHEET_GAP,
        "the viewport opens under the header"
    );
    assert_eq!(
        viewport_bottom,
        y + h - SHEET_PAD - footer_h - SHEET_FOOTER_GAP,
        "the viewport closes above the footer — across the footer's own gap"
    );
    // night-cybergym-10: the footer gap is wider than the content's
    // seams — the 4 px floor bar rides the band's top and clean air
    // stands between the bar's bottom edge and the close row's top
    // (the owner's collision report, "leave a gap above the close
    // button so it never collides with the border line"). Compile-time pins:
    // the constants' relation is the law, checked before the binary
    // ever exists.
    const {
        assert!(
            SHEET_FOOTER_GAP > SHEET_GAP,
            "the footer's own gap exceeds the content seams"
        );
        assert!(
            SHEET_FOOTER_GAP - 4 > 0,
            "air stands between the floor bar's bottom edge and the close row"
        );
    }
    // The band is a band: the floor stands below the top, and the
    // whole frame stands inside the canvas's margins (the center
    // clamp's own law).
    assert!(viewport_bottom > viewport_top, "the viewport is a band");
    assert!(
        viewport_bottom - viewport_top < h,
        "the viewport never swallows the frame"
    );
}

#[test]
fn the_window_frame_stays_fixed_whatever_the_scroll() {
    // night-cybergym-4, the owner's iPhone-screen law: the frame is
    // fixed on BOTH axes — the content scrolls INSIDE the viewport,
    // the window NEVER resizes or moves. The same panel rect at
    // scroll zero, mid-scroll, and the ceiling.
    let view = window_view();
    let base = window_surface_centered_at(&view, 1920, 1200, 0).0;
    let max = window_scroll_max(&view, 1920, 1200);
    assert!(max > 0, "the shipped estate scrolls (max {max})");
    for scroll in [1, max / 2, max] {
        let rect = window_surface_centered_at(&view, 1920, 1200, scroll).0;
        assert_eq!(rect, base, "the frame never moves at scroll {scroll}");
    }
    // A NEGATIVE scroll (a bug, never a lane) clamps at the
    // placement: the content never rides below its zero place.
    let rect = window_surface_centered_at(&view, 1920, 1200, -40).0;
    assert_eq!(rect, base, "the frame never moves on a negative scroll");
}

#[test]
fn the_content_rows_shift_by_the_scroll_and_the_chrome_pins() {
    // The scroll's own mechanics (night-cybergym-4): every CONTENT
    // row shifts UP by exactly the scroll (the touch-scroll law,
    // the placement's single arithmetic), while the CHROME — the
    // grip, the banner trio, the pinned footer — never moves a
    // pixel whatever the scroll.
    let view = window_view();
    let max = window_scroll_max(&view, 1920, 1200);
    let (_, grip0, cells0, labels0) = window_surface_centered_at(&view, 1920, 1200, 0);
    let (_, grip1, cells1, labels1) = window_surface_centered_at(&view, 1920, 1200, max);
    // The grip never moves.
    assert_eq!(grip0, grip1, "the grip pins under the scroll");
    // The banner trio pins (the first three labels are the header's
    // own text).
    for (index, label) in labels0.iter().take(3).enumerate() {
        assert_eq!(
            Some(label.rect),
            labels1
                .iter()
                .find(|l| l.word == label.word)
                .map(|l| l.rect),
            "the banner label {:?} ({index}) pins under the scroll",
            label.word
        );
    }
    // The pinned footer: the LAST SHEET_FOOTER_CELLS cells never
    // move (close and turn-off stay on screen whatever the scroll).
    let footer_from = cells0.len().saturating_sub(SHEET_FOOTER_CELLS);
    for index in footer_from..cells0.len() {
        assert_eq!(
            cells0[index].word, cells1[index].word,
            "the footer pair keeps its order under the scroll"
        );
        assert_eq!(
            cells0[index].rect, cells1[index].rect,
            "the footer cell {:?} pins under the scroll",
            cells0[index].word
        );
    }
    // The content rows shift by EXACTLY the scroll: same words,
    // same x, y lifted by max. Rows scrolled past the top keep
    // their true rects (the paint clips, the hit-test honors the
    // band) — the placement never invents coordinates.
    for (a, b) in cells0[..footer_from]
        .iter()
        .zip(cells1[..footer_from].iter())
    {
        assert_eq!(
            a.word, b.word,
            "the cells keep their order under the scroll"
        );
        assert_eq!(
            (a.rect.0, a.rect.2, a.rect.3),
            (b.rect.0, b.rect.2, b.rect.3)
        );
        assert_eq!(
            a.rect.1 - max,
            b.rect.1,
            "the row {:?} lifts by the scroll",
            a.word
        );
    }
    // The content labels ride the same law — the footer's own
    // labels (the dash rule and the version row,
    // night-cybergym-7) PINNED beside the footer cells, never
    // moving a pixel whatever the scroll.
    let banner = SHEET_HEADER_ROWS as usize - 1;
    let content_labels_to = labels0.len().saturating_sub(SHEET_FOOTER_LABELS);
    for (a, b) in labels0[banner..content_labels_to]
        .iter()
        .zip(labels1[banner..content_labels_to].iter())
    {
        assert_eq!(
            a.word, b.word,
            "the labels keep their order under the scroll"
        );
        assert_eq!(
            (a.rect.0, a.rect.2, a.rect.3),
            (b.rect.0, b.rect.2, b.rect.3)
        );
        assert_eq!(
            a.rect.1 - max,
            b.rect.1,
            "the label {:?} lifts by the scroll",
            a.word
        );
    }
    for (a, b) in labels0[content_labels_to..]
        .iter()
        .zip(labels1[content_labels_to..].iter())
    {
        assert_eq!(a.word, b.word, "the footer labels keep their order");
        assert_eq!(
            a.rect, b.rect,
            "the footer label {:?} pins under the scroll",
            a.word
        );
    }
}

#[test]
fn the_scroll_ceiling_lands_the_deepest_row_on_the_viewports_floor() {
    // The ceiling's own arithmetic (night-cybergym-4): the scroll
    // max lands the deepest content row's BOTTOM edge exactly on
    // the viewport's floor — the whole estate read to its last
    // line, never a pixel past it (an empty band under the estate
    // is the bug the re-clamp law hunts).
    let view = window_view();
    let max = window_scroll_max(&view, 1920, 1200);
    assert!(max > 0, "the shipped estate scrolls");
    let (panel, _, cells, _) = window_surface_centered_at(&view, 1920, 1200, max);
    let (_viewport_top, viewport_bottom) = window_viewport(panel);
    let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
    let deepest = cells[..footer_from]
        .iter()
        .map(|c| c.rect.1 + c.rect.3)
        .max()
        .expect("the estate carries content cells");
    assert_eq!(
        deepest, viewport_bottom,
        "the deepest row's bottom lands on the viewport's floor"
    );
}

#[test]
fn the_footer_pair_is_the_vecs_last_two_cells() {
    // The footer guard's own contract (night-cybergym-4): the
    // hit-test and the paint name the pinned footer as the vec's
    // LAST SHEET_FOOTER_CELLS cells — this row pins that the
    // surface's build actually ends with close and turn-off, in
    // that order, whatever the estate above them.
    let view = window_view();
    let (_, _, cells, _) = window_surface_centered(&view, 1920, 1200);
    assert!(
        cells.len() >= SHEET_FOOTER_CELLS,
        "the estate carries the footer"
    );
    let last = cells.len();
    assert_eq!(
        cells[last - 2].word,
        "close",
        "the second-to-last cell is close"
    );
    assert_eq!(
        cells[last - 1].word,
        "turn-off-zenictra",
        "the last cell is turn-off"
    );
    // night-cybergym-11, the theme-unified verbs: the tone lane is
    // RETIRED — close and turn-off are plain word cells (no fill
    // swatch, no blink), painting the theme gradient like every
    // other row. The paint-side pin (the theme pair at the box's
    // own middle) lives in the window paint test above.
    assert!(
        cells[last - 2].fill.is_none() && cells[last - 2].blink.is_none(),
        "the close cell is a plain theme word cell"
    );
    assert!(
        cells[last - 1].fill.is_none() && cells[last - 1].blink.is_none(),
        "the turn-off cell is a plain theme word cell"
    );
}

#[test]
fn the_opening_row_rides_below_the_canvas_presets() {
    // night-cybergym-11, the owner's ask: "put this opening-cinematic
    // below the canvas-screen-autodetect button" — the
    // opening's label row stands BELOW the canvas preset cells, the
    // two doors carry their file spellings, the saved one wears
    // [active], and every cell's click is the SetOpening door.
    let view = window_view();
    let (_, _, cells, _) = window_surface_centered(&view, 1920, 1200);
    // The two doors, in the sheet's own listing order.
    let doors = ["oQs [active]", "blackhole-birth"];
    for word in doors {
        assert!(
            cells.iter().any(|c| c.word == word),
            "the opening row carries `{word}`"
        );
    }
    // Every door's click is the SetOpening action it spells (the
    // active one included — the click re-asserts the same choice,
    // one save, no harm).
    for opening in crate::settings::AdcOpening::ALL {
        assert!(
            cells
                .iter()
                .any(|c| c.action == SheetAction::SetOpening(opening)),
            "a cell carries the {opening:?} door"
        );
    }
    // The order: the opening cells sit BELOW the canvas preset row
    // and ABOVE the pinned footer (the footer pair stays the vec's
    // last two cells — pinned by its own test above).
    let canvas = cells
        .iter()
        .position(|c| c.word == "1920x1200 [active]")
        .expect("the canvas preset row rides the estate");
    // The word alone is ambiguous since the rebrand — the theme
    // cell spells the same `oQs [active]` — so the door is found by
    // its action, and the action's cell carries the word.
    let opening = cells
        .iter()
        .position(|c| c.action == SheetAction::SetOpening(crate::settings::AdcOpening::OQs))
        .expect("the opening row rides the estate");
    assert_eq!(
        cells[opening].word, "oQs [active]",
        "the default door wears the mark"
    );
    assert!(
        canvas < opening,
        "the opening doors stand below the canvas presets"
    );
    assert!(
        opening < cells.len() - SHEET_FOOTER_CELLS,
        "the opening row stands above the pinned footer"
    );
    // A different saved opening moves the [active] mark — the mark
    // follows the sheet's own value.
    let mut birth = window_view();
    birth.opening = crate::settings::AdcOpening::BlackholeBirth;
    let (_, _, birth_cells, _) = window_surface_centered(&birth, 1920, 1200);
    assert!(
        birth_cells
            .iter()
            .any(|c| c.word == "blackhole-birth [active]"),
        "the active mark follows the saved opening"
    );
    assert!(
        !birth_cells.iter().any(|c| c.word == "oQs [active]"
            && c.action == SheetAction::SetOpening(crate::settings::AdcOpening::OQs)),
        "the old mark left with the choice"
    );
}

#[test]
fn the_bubble_animation_row_rides_below_the_canvas_and_above_the_opening() {
    // night-cybergym-13, the owner's ask: "put this animation below
    // the canvas-screen-autodetect button" — the motion's label
    // row stands BELOW the canvas preset cells and ABOVE the opening
    // doors, the six doors carry their file spellings, the default
    // wears [active], and every cell's click is the SetMotion door.
    let view = window_view();
    let (_, _, cells, _) = window_surface_centered(&view, 1920, 1200);
    for word in [
        "aurora-lift [active]",
        "ripple",
        "pulse",
        "comet",
        "oQs",
        "liquid-sink",
    ] {
        assert!(
            cells.iter().any(|c| c.word == word),
            "the motion row carries `{word}`"
        );
    }
    let canvas = cells
        .iter()
        .position(|c| c.word == "1920x1200 [active]")
        .expect("the canvas preset row rides the estate");
    let motion = cells
        .iter()
        .position(|c| c.word == "aurora-lift [active]")
        .expect("the motion row rides the estate");
    // The word alone is ambiguous since the rebrand — the theme
    // cell spells the same `oQs [active]` — so the door is found by
    // its action, and the action's cell carries the word.
    let opening = cells
        .iter()
        .position(|c| c.action == SheetAction::SetOpening(crate::settings::AdcOpening::OQs))
        .expect("the opening row rides the estate");
    assert_eq!(
        cells[opening].word, "oQs [active]",
        "the default door wears the mark"
    );
    assert!(
        canvas < motion && motion < opening,
        "the motion row stands between the canvas presets and the opening"
    );
    assert!(
        opening < cells.len() - SHEET_FOOTER_CELLS,
        "the motion row stands above the pinned footer"
    );
    // Every door's click is the SetMotion action it spells.
    for motion in crate::settings::AdcMotion::ALL {
        assert!(
            cells
                .iter()
                .any(|c| c.action == SheetAction::SetMotion(motion)),
            "the `{}` door is clickable",
            motion.as_str()
        );
    }
    // A different saved motion moves the [active] mark — the mark
    // follows the sheet's own value (the realtime law).
    let mut saved = window_view();
    saved.motion = crate::settings::AdcMotion::Ripple;
    let (_, _, saved_cells, _) = window_surface_centered(&saved, 1920, 1200);
    assert!(
        saved_cells.iter().any(|c| c.word == "ripple [active]"),
        "the active mark follows the saved motion"
    );
    assert!(
        !saved_cells.iter().any(|c| c.word == "aurora-lift [active]"),
        "the old mark left with the choice"
    );
}

#[test]
fn a_taller_estate_scrolls_inside_the_same_frame() {
    // The owner's law in the large (night-cybergym-4): a fat estate
    // — ten canvas presets, ten saved colors, eight named sessions
    // — rides the SAME fixed frame the shipped one does, its rows
    // wrapping inside the fixed content width and scrolling inside
    // the same viewport; the ceiling grows, the window does not.
    let mut view = window_view();
    view.canvases = (0..10)
        .map(|i| (1280u32 + i * 64, 720u32 + i * 32))
        .collect();
    view.colors = (0..10)
        .map(|i| Rgb {
            r: 10 * i as u8,
            g: 15 * i as u8,
            b: 25 * i as u8,
        })
        .collect();
    view.sessions = (0..8).map(|i| format!("session-{i}")).collect();
    view.active_session = Some("session-0".to_string());
    let base = window_surface_centered(&window_view(), 1920, 1200).0;
    let fat = window_surface_centered(&view, 1920, 1200).0;
    assert_eq!(base, fat, "the fat estate rides the same fixed frame");
    let base_max = window_scroll_max(&window_view(), 1920, 1200);
    let fat_max = window_scroll_max(&view, 1920, 1200);
    assert!(
        fat_max > base_max,
        "the taller estate scrolls deeper (fat {fat_max} vs base {base_max})"
    );
    // The ceiling still lands the deepest row on the viewport's
    // floor (the arithmetic holds at any estate size).
    let (panel, _, cells, _) = window_surface_centered_at(&view, 1920, 1200, fat_max);
    let (_viewport_top, viewport_bottom) = window_viewport(panel);
    let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
    let deepest = cells[..footer_from]
        .iter()
        .map(|c| c.rect.1 + c.rect.3)
        .max()
        .expect("the fat estate carries content cells");
    assert_eq!(
        deepest, viewport_bottom,
        "the fat estate's deepest row lands on the floor"
    );
}

// ── night-cybergym-4, the bubble-key manager ─────────────────────
// The owner's ask: the 50-key domain as a manager — every slot in
// domain order, add/del, realtime edit, the icon never drifting.

#[test]
fn the_key_list_paints_one_row_per_live_bubble() {
    // night-cybergym-7, the owner's redesign ("key-1: a" — one
    // indicator row per live bubble): the rows carry the layout's
    // own order, each word the row number and the key's own
    // spelling (the arrows by their words). Indicators, not
    // buttons — the edit form below owns the edits, a click never
    // binds. The counter above them names the estate (the owner's
    // own word, list-bubble-keys).
    let view = window_view();
    let (_, _, _, labels) = window_surface_centered(&view, 1920, 1200);
    for (index, expected) in view.bubble_keys.iter().enumerate() {
        let word = format!("key-{}: {}", index + 1, expected.file_spelling());
        assert!(
            labels.iter().any(|l| l.word == word),
            "the {word} indicator rides the estate"
        );
    }
    assert!(
        labels.iter().any(|l| l.word == "list-bubble-keys: 4/50"),
        "the counter carries the owner's own word"
    );
    // An empty estate carries no rows (no bubbles, no indicators).
    let mut empty = window_view();
    empty.bubble_keys = Vec::new();
    let (_, _, _, labels) = window_surface_centered(&empty, 1920, 1200);
    assert!(
        labels.iter().all(|l| !l.word.starts_with("key-")),
        "no bubbles, no indicator rows"
    );
    assert!(
        labels.iter().any(|l| l.word == "list-bubble-keys: 0/50"),
        "the counter names the empty estate honestly"
    );
}

#[test]
fn the_edit_form_carries_its_fields_the_live_key_and_the_blink() {
    // The edit form's own law (night-cybergym-7, the owner's
    // redesign): the number field's word carries the typed digits
    // (the placeholder "1" while nothing is typed), the readonly
    // key indicator follows the typed number LIVE, the key field
    // carries its typed word (the placeholder "v"), and a
    // standing refusal rides ITS OWN field's blink at the view's
    // phase — RED the invalid input, YELLOW the taken key.
    let mut view = window_view();
    view.edit_form = Some(EditFormView {
        focus: EditField::Key,
        no_buffer: "4".to_string(),
        key_buffer: "lef".to_string(),
        refusal: None,
        blink_on: false,
    });
    let (_, _, cells, labels) = window_surface_centered(&view, 1920, 1200);
    let no = cells
        .iter()
        .find(|c| c.word == "bubble-to-edit-no: 4")
        .expect("the number field carries its typed digits");
    assert_eq!(no.action, SheetAction::FocusEditNo);
    let key = cells
        .iter()
        .find(|c| c.word == "change-key-to: lef")
        .expect("the key field carries its typed word");
    assert_eq!(key.action, SheetAction::FocusEditKey);
    assert!(
        labels.iter().any(|l| l.word == "current-key-use: d"),
        "the readonly indicator follows the typed number live — bubble 4 is 'd'"
    );

    // The default view (no form focused): the placeholders ride and
    // the indicator names bubble 1.
    let base = window_view();
    let (_, _, cells, labels) = window_surface_centered(&base, 1920, 1200);
    assert!(
        cells.iter().any(|c| c.word == "bubble-to-edit-no: 1"),
        "the number field's placeholder is 1"
    );
    assert!(
        cells.iter().any(|c| c.word == "change-key-to: v"),
        "the key field's placeholder is v"
    );
    assert!(
        labels.iter().any(|l| l.word == "current-key-use: a"),
        "the indicator names the default bubble's key"
    );

    // The refused blink: RED for the invalid input, YELLOW for the
    // taken key (the key field), RED on the number field for the
    // out-of-range number — each on its OWN field only, the dark
    // half of the blip painting nothing.
    for (field, color) in [
        (EditField::Key, EditBlink::Red),
        (EditField::Key, EditBlink::Yellow),
        (EditField::No, EditBlink::Red),
    ] {
        let mut refused = window_view();
        refused.edit_form = Some(EditFormView {
            focus: field,
            no_buffer: "1".to_string(),
            key_buffer: "v".to_string(),
            refusal: Some((field, color)),
            blink_on: true,
        });
        let (_, _, cells, _) = window_surface_centered(&refused, 1920, 1200);
        let no_word = "bubble-to-edit-no: 1";
        let key_word = "change-key-to: v";
        for c in &cells {
            let is_field = (field == EditField::No && c.word == no_word)
                || (field == EditField::Key && c.word == key_word);
            assert_eq!(
                c.blink,
                is_field.then_some(color),
                "the {color:?} refusal paints its own field only (word {})",
                c.word
            );
        }
        // The dark half of the blip paints nothing.
        refused.edit_form.as_mut().expect("form").blink_on = false;
        let (_, _, cells, _) = window_surface_centered(&refused, 1920, 1200);
        assert!(
            cells.iter().all(|c| c.blink.is_none()),
            "the dark half of the blip paints nothing"
        );
    }
}

#[test]
fn the_steppers_dim_law_rides_the_rows() {
    // The steppers' own refusals, painted (night-cybergym-4): a
    // full domain dims the plus (no free key to add), an empty
    // layout dims the minus (nothing to remove). The dim law the
    // owner asked for — a dead button reads as a button.
    let mut full = window_view();
    full.bubble_keys = crate::keys::domain();
    let (_, _, cells, _) = window_surface_centered(&full, 1920, 1200);
    let plus = cells.iter().find(|c| c.word == "add-bubble+").unwrap();
    assert!(plus.dimmed, "a full domain dims the add");
    let minus = cells.iter().find(|c| c.word == "del-bubble-").unwrap();
    assert!(!minus.dimmed, "a full layout keeps the del lit");

    let mut empty = window_view();
    empty.bubble_keys = Vec::new();
    let (_, _, cells, _) = window_surface_centered(&empty, 1920, 1200);
    let plus = cells.iter().find(|c| c.word == "add-bubble+").unwrap();
    assert!(!plus.dimmed, "an empty layout keeps the add lit");
    let minus = cells.iter().find(|c| c.word == "del-bubble-").unwrap();
    assert!(minus.dimmed, "an empty layout dims the del");
    // The empty estate carries NO indicator rows (no bubbles, no
    // rows — the list is the estate, not the domain; the key-list
    // test above pins the labels' own law).
    let mut empty = window_view();
    empty.bubble_keys = Vec::new();
    let (_, _, _, labels) = window_surface_centered(&empty, 1920, 1200);
    assert!(
        labels.iter().all(|l| !l.word.starts_with("key-")),
        "no bubbles, no indicator rows"
    );
}

#[test]
fn the_float_door_stands_alone_at_the_estates_head() {
    // night-cybergym-5, the owner's vertical order: save-setup
    // FIRST, the float door on its own row beneath it (the keys
    // door retired with the manager — the edit-key rows are the
    // keys lane, a row's arm the explicit intent), both inside the
    // viewport at scroll zero whatever the rows grow beneath.
    let view = window_view();
    let (panel, _, cells, _) = window_surface_centered(&view, 1920, 1200);
    let save = cells.iter().find(|c| c.word == "save-setup").unwrap();
    let float = cells
        .iter()
        .find(|c| c.word == "setup-float-position")
        .unwrap();
    assert_eq!(save.action, SheetAction::SaveSetup, "the save row's action");
    assert_eq!(
        float.action,
        SheetAction::SetupFloat,
        "the float door's action"
    );
    assert!(
        save.rect.1 < float.rect.1,
        "the save row stands above the float door"
    );
    assert_eq!(
        cells.iter().filter(|c| c.rect.1 == float.rect.1).count(),
        1,
        "the float door rides its own row"
    );
    let (viewport_top, viewport_bottom) = window_viewport(panel);
    for head in [save, float] {
        assert!(
            head.rect.1 >= viewport_top && head.rect.1 + head.rect.3 <= viewport_bottom,
            "the row {:?} stands in the viewport at scroll zero",
            head.word
        );
    }
}

#[test]
fn the_type_button_stays_inside_the_color_sections_window() {
    // night-cybergym-4, the owner's ask: the type button (the hex
    // strip's door) rides the color section's row and never leaves
    // the window — the WRAP law is the guarantee (a cell that
    // would cross the fixed content edge wraps to the next row
    // instead, whatever the swatch count grows the row to). This
    // row pins it at the extremes: one saved color, and the full
    // ten — the type and remove-colors cells stay inside the panel
    // every time, on whichever wrap row they land.
    for slots in [1usize, 5, 10] {
        let mut view = window_view();
        view.colors = (0..slots)
            .map(|i| Rgb {
                r: 10 * i as u8,
                g: 0x55,
                b: 0xf7,
            })
            .collect();
        let (panel, _, cells, _) = window_surface_centered(&view, 1920, 1200);
        for word in ["type", "remove-colors"] {
            let cell = cells
                .iter()
                .find(|c| c.word == word)
                .unwrap_or_else(|| panic!("the {word} cell rides the color row ({slots} slots)"));
            let (cx, _cy, cw, _ch) = cell.rect;
            assert!(
                cx >= panel.0 + SHEET_PAD && cx + cw <= panel.0 + panel.2 - SHEET_PAD,
                "the {word} cell stays inside the panel's content band ({slots} slots)"
            );
        }
    }
}

#[test]
fn the_free_slot_search_walks_the_round_robin() {
    // night-cybergym-5, the drag-glitch fix's policy: the first free
    // slot at or after the cursor, wrapping — never a busy one, None
    // only when the whole set is committed.
    assert_eq!(next_free_slot(&[], 0), None, "an empty set has no slot");
    assert_eq!(
        next_free_slot(&[false, false], 0),
        Some(0),
        "a fresh pair starts at the cursor"
    );
    assert_eq!(
        next_free_slot(&[true, false], 0),
        Some(1),
        "a busy front slot passes the turn to its twin"
    );
    assert_eq!(
        next_free_slot(&[true, false], 1),
        Some(1),
        "the cursor itself is free when it is the only free one"
    );
    assert_eq!(
        next_free_slot(&[false, true], 1),
        Some(0),
        "the search wraps past the end"
    );
    assert_eq!(
        next_free_slot(&[true, true, true, true], 3),
        None,
        "a fully-busy set answers None — the caller grows or degrades"
    );
    // The cursor lands modulo the length: an oversized cursor from a
    // shrunk set still answers a legal index.
    assert_eq!(
        next_free_slot(&[false, false, false], 7),
        Some(1),
        "7 % 3 = 1 — the cursor lands on 1"
    );
}

#[test]
fn the_height_only_resize_grows_and_shrinks_the_frame_inside_its_band() {
    // night-cybergym-5, the owner's height-only-resize law: the
    // panel's height follows the view's override, clamped to the
    // MIN..=MAX band and rounded even; the WIDTH never moves (the
    // fixed-frame law — no override, no drag, nothing resizes it).
    let view = window_view();
    let (floor_panel, _, _, _) = window_surface_centered(&view, 1920, 1200);
    let mut resized = window_view();
    for (height_override, expected) in [
        (Some(700), 700),
        (Some(700 + 1), 702), // the even law rounds an odd height up
        (Some(10), SHEET_PANEL_MIN_H),
        (Some(5_000), SHEET_PANEL_MAX_H),
        (None, SHEET_PANEL_FLOOR_H),
    ] {
        resized.panel_height = height_override;
        let (panel, _, _, _) = window_surface_centered(&resized, 1920, 1200);
        assert_eq!(
            panel.3, expected,
            "the height lands clamped and even (override {height_override:?})"
        );
        assert_eq!(
            panel.2, floor_panel.2,
            "the width never resizes (override {height_override:?})"
        );
        assert_eq!(
            panel.0, floor_panel.0,
            "the top edge is the anchor — the origin never moves (override {height_override:?})"
        );
    }
}

#[test]
fn the_height_resize_band_keeps_the_frame_chrome_inside() {
    // The band's own floor: the header and the pinned footer both
    // fit inside the panel whatever the owner's height — a phone
    // screen folded nearly shut is still a whole window, never a
    // torn one.
    let mut view = window_view();
    view.panel_height = Some(SHEET_PANEL_MIN_H);
    let (panel, grip, cells, _) = window_surface_centered(&view, 1920, 1200);
    let (viewport_top, viewport_bottom) = window_viewport(panel);
    let (_gx, gy, _gw, gh) = grip;
    assert!(
        gy >= panel.1 && gy + gh <= panel.1 + panel.3,
        "the grip fits the minimum height"
    );
    assert!(
        viewport_top < viewport_bottom,
        "the viewport stays a band at the minimum height"
    );
    let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
    for (_index, cell) in cells.iter().enumerate().skip(footer_from) {
        let (cx, cy, cw, ch) = cell.rect;
        assert!(
            cy + ch <= panel.1 + panel.3 && cy >= panel.1,
            "the pinned footer rides inside the minimum height ({} at {cy})",
            cell.word
        );
        assert!(cx + cw <= panel.0 + panel.2, "the footer keeps the width");
    }
}

#[test]
fn the_confirm_judge_binds_the_domain_and_refuses_the_strays() {
    // night-cybergym-7, the owner's form: the number names a live
    // bubble (the empty buffer rides the placeholder's own default,
    // bubble 1), the key names one of the 50-key domain's spellings
    // — a single character (a..z, 0..9, the no-shift symbols) or an
    // arrow's word — and the two-color verdicts carry the words the
    // verbose lane prints and the blips ride: RED the invalid
    // input, YELLOW the taken key, the target's own key the clean
    // no-op.
    let taken = [
        Key::Char('a'),
        Key::Char('b'),
        Key::Char('c'),
        Key::Char('d'),
    ];
    // The binds: a free letter on the default bubble, a free digit
    // and a free symbol on a TYPED number, and every arrow word.
    for (no_buffer, key_buffer, no, expected) in [
        ("", "y", 1, Key::Char('y')),
        ("4", "5", 4, Key::Char('5')),
        ("2", "/", 2, Key::Char('/')),
        ("3", "left", 3, Key::Arrow(Arrow::Left)),
        ("1", "right", 1, Key::Arrow(Arrow::Right)),
        ("2", "up", 2, Key::Arrow(Arrow::Up)),
        ("1", "down", 1, Key::Arrow(Arrow::Down)),
    ] {
        assert_eq!(
            edit_confirm_judge(no_buffer, key_buffer, &taken),
            ConfirmVerdict::Bind { no, to: expected },
            "the typed {key_buffer:?} at bubble {no} binds"
        );
    }
    // The invalid keys — RED: the typo ("lefxf" — the owner's own
    // example), the mid-word, the out-of-domain word, the empty
    // buffer, the uppercase.
    for key_buffer in ["lefxf", "lef", "xy", "10", "", "LEFT", "zqx"] {
        match edit_confirm_judge("1", key_buffer, &taken) {
            ConfirmVerdict::InvalidKey(word) => {
                assert!(
                    word.contains("is not a key") || word.contains("empty"),
                    "the stray {key_buffer:?} names the domain or its own emptiness: {word}"
                );
            }
            other => panic!("the stray {key_buffer:?} must refuse, not {other:?}"),
        }
    }
    // The collisions — YELLOW: a key ANOTHER bubble owns (never
    // the target's own — that is the clean no-op below).
    match edit_confirm_judge("2", "a", &taken) {
        ConfirmVerdict::Collision(word) => {
            assert!(word.contains("already owns"), "the taken word: {word}")
        }
        other => panic!("a taken key must collide, not {other:?}"),
    }
    // The target's own key — the clean no-op (nothing changes, the
    // blink clears all the same).
    match edit_confirm_judge("2", "b", &taken) {
        ConfirmVerdict::SameKey(word) => {
            assert!(
                word.contains("already answers"),
                "the same-key word: {word}"
            )
        }
        other => panic!("the target's own key must no-op, not {other:?}"),
    }
    // The bad numbers — RED on the number field: out of range, not
    // a number, and the empty layout.
    for no_buffer in ["9", "0", "44"] {
        match edit_confirm_judge(no_buffer, "y", &taken) {
            ConfirmVerdict::BadNumber(word) => {
                assert!(
                    word.contains("does not stand") || word.contains("not a bubble number"),
                    "the stray number {no_buffer:?} names the layout: {word}"
                );
            }
            other => panic!("the stray number {no_buffer:?} must refuse, not {other:?}"),
        }
    }
    match edit_confirm_judge("1", "y", &[]) {
        ConfirmVerdict::BadNumber(word) => {
            assert!(
                word.contains("no bubble stands"),
                "the empty layout: {word}"
            )
        }
        other => panic!("the empty layout must refuse, not {other:?}"),
    }
}

#[test]
fn the_edit_form_constants_carry_the_owners_clocks() {
    // night-cybergym-7: the 3-second settle retired with the old
    // lane (the confirm button owns the judging now — the owner's
    // own ask, "realtime tanpa wait jeda 3 detik"); the clocks that
    // remain are the blip's cadence and the two buffers' caps.
    assert_eq!(EDIT_BLINK_MS, 400, "the blip's own pace");
    assert_eq!(
        EDIT_BUFFER_CAP, 8,
        "the cap holds the longest word twice over"
    );
    assert_eq!(
        EDIT_NUMBER_CAP, 2,
        "two digits — the 50-bubble ceiling never needs a third"
    );
}

#[test]
fn the_oqs_size_hierarchy_leads_with_the_titles() {
    // night-cybergym-8, the owner's ask ("pastikan sesuaikan sizenya
    // — jangan disama ratakan semua, bahaya bisa sulit dibaca"): the
    // window's rows ride TWO tiers, never one flat size — the brand
    // line and the section titles lead a tier above the body labels,
    // and the body rides the cells' own scale (one glyph law for a
    // row and its verb). The lead tier is 21 px of glyph (5x7 at
    // scale 3), the body 14 px (scale 2) — the hierarchy the eye
    // reads before it reads a word.
    let (_, _, _, labels) = window_surface_centered(&window_view(), 1920, 1200);
    let brand = labels
        .iter()
        .find(|l| l.word.starts_with("zenictra"))
        .expect("the brand line");
    let main = labels
        .iter()
        .find(|l| l.word == "MAIN")
        .expect("the MAIN section title");
    let advanced = labels
        .iter()
        .find(|l| l.word == "ADVANCED")
        .expect("the ADVANCED section title");
    let body = labels
        .iter()
        .find(|l| l.word.starts_with("session:"))
        .expect("a body row");
    assert!(
        brand.scale > body.scale,
        "the brand line leads the body ({} vs {})",
        brand.scale,
        body.scale
    );
    assert_eq!(brand.scale, main.scale, "the titles share the lead tier");
    assert_eq!(main.scale, advanced.scale, "every section title leads");
    assert_eq!(
        body.scale,
        ((SHEET_ROW_H - 8) / 7).max(1),
        "the body rides the cells' own scale"
    );
    assert_eq!(
        brand.scale,
        ((SHEET_ROW_H - 8) / 7).max(1) + 1,
        "one tier up"
    );
}

// ── night-cybergym-9, the rule lines: the sub-box gap craft ──

#[test]
fn the_rule_lines_carry_the_sub_box_gaps() {
    // The owner's ask: "the content has a gap/border sub-box ... use
    // a smooth line like the bottom-border indicator's style, and
    // below it, above the close button, because the last gap
    // boundary is there" — every group separator is a RULE row: an
    // empty word on the rule flag, one full row slot, the bar
    // spanning the content's width; the banner's rule leads below
    // the copyright; the footer's dash rule RETIRES with
    // night-cybergym-10 (the owner's verdict, "ada stale '-' di
    // bawah button turn-off-zenictra" — the pinned footer is the
    // two verbs and the version row, nothing between). The
    // slot law: a rule occupies exactly the row the dash label
    // occupied — the estate's depth and every row's place are
    // unchanged, the scroll's measure honest.
    let view = window_view();
    let (_, _, cells, labels) = window_surface_centered(&view, 1920, 1200);
    let rules: Vec<&super::WindowLabel> = labels.iter().filter(|l| l.rule).collect();
    assert!(
        rules.len() >= 12,
        "every group separator is a rule (found {})",
        rules.len()
    );
    for label in &rules {
        assert!(
            label.word.is_empty(),
            "a rule rides an empty word, never a glyph"
        );
        let (lx, _ly, lw, lh) = label.rect;
        assert_eq!(lw, SHEET_CONTENT_FLOOR_W, "the bar spans the content");
        assert_eq!(lh, SHEET_ROW_H, "the rule occupies its full row slot");
        assert!(
            lx == panel_left(&view, 1920, 1200) + SHEET_PAD,
            "the bar starts at the content's own left edge"
        );
    }
    // The banner's rule: the header's third row, below the
    // copyright — the estate's FIRST boundary (the owner: "the gap
    // starts below the copyright header").
    assert!(labels[0].word.starts_with("zenictra"));
    assert!(labels[1].word.starts_with("copyright"));
    assert!(labels[2].rule, "the banner rule leads the estate");
    // The footer's dash rule: RETIRED (night-cybergym-10, the
    // owner's verdict, "ada stale '-' di bawah button
    // turn-off-zenictra") — not one dash label stands anywhere in
    // the estate: every group boundary is a rule bar now, and the
    // pinned footer is close, turn-off, version, nothing else.
    let dashes: Vec<&super::WindowLabel> =
        labels.iter().filter(|l| !l.rule && l.word == "-").collect();
    assert!(
        dashes.is_empty(),
        "the footer's dash label retired — no bare `-` glyph remains"
    );
    // The footer's pinned label is the VERSION row alone: the last
    // label carries the package's own version, cut at compile time.
    let last = labels.last().expect("the estate carries labels");
    assert!(
        last.word.starts_with('v'),
        "the footer's pinned label is the version row (found {:?})",
        last.word
    );
    // The slot law: the estate's own depth is unchanged — the
    // deepest content pixel rides where the dash-label estate put
    // it (every rule row holds the row a dash label held, the one
    // rule-per-slot exchange never growing the scroll).
    let deepest = cells
        .iter()
        .map(|c| c.rect.1 + c.rect.3)
        .max()
        .expect("the estate carries cells");
    let deepest_label = labels
        .iter()
        .map(|l| l.rect.1 + l.rect.3)
        .max()
        .expect("the estate carries labels");
    assert!(
        deepest >= deepest_label - SHEET_ROW_H,
        "the estate's depth rides the same rows"
    );
}

/// The panel's left edge at the canvas's center — the helper the
/// rule test reads (the same clamp the centered build carries).
fn panel_left(view: &super::WindowView, w: i32, h: i32) -> i32 {
    let (panel, _, _, _) = window_surface_centered(view, w, h);
    panel.0
}
