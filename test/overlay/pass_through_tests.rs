// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The pass-through schedule played against a MODELLED compositor.
//!
//! What the model is: the laws read from kwin's and wlroots' sources
//! — the request buffered until a flush, the input region applied
//! when the compositor processes the commit (never when the client
//! writes it), the pointer focus re-evaluated on motion and on button
//! (never on a region change), the focus frozen while a touch or a
//! button is held, the implicit grab carrying the release to the
//! surface that saw the press — reduced to one struct. What it is
//! not: a compositor. No seat exists for this lane in CI (the proof
//! seat's headless sway has no input backend, so the virtual pointer
//! never reaches it), and the model says so by being a model.
//!
//! The rows pin the order itself: the old order (the press written
//! while the ring region still stood) is the control that echoes,
//! the new order is the row that does not, and the stamp identity is
//! the net for the orders no client can rule out (a stalled
//! compositor, a frozen focus).

use super::*;
use crate::overlay::scene::echo_verdict;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Focus {
    Overlay,
    App,
}

/// The owner's bubble: a 48 px box whose outer 12 px band is the
/// overlay's ring and whose center is the app's own pixel.
const BUBBLE: (i32, i32, i32) = (100, 100, 48);
const BAND: i32 = 12;

/// The pointer resting on the ring's left band.
const ON_RING: (i32, i32) = (104, 124);

struct Seat {
    /// The region as the compositor APPLIED it: true = the rings
    /// stand, false = the empty window.
    applied: bool,
    /// The commit still buffered on the client's wire.
    wire: Option<bool>,
    cursor: (i32, i32),
    focus: Focus,
    /// The focus that saw the press — the implicit grab's holder.
    grab: Option<Focus>,
    buttons: u32,
    /// The seat's touch sequence: kwin freezes the pointer focus
    /// while any touch point is down.
    touch_held: bool,
    /// A compositor whose loop reads the Wayland socket before the
    /// input fd: the press waits for the next loop pass.
    stalled: bool,
    pending_press: bool,
    clock_ms: u32,
    overlay_inbox: Vec<(bool, u32)>,
    app_inbox: Vec<(bool, u32)>,
}

impl Seat {
    fn new() -> Self {
        Self {
            applied: true,
            wire: None,
            cursor: ON_RING,
            focus: Focus::Overlay,
            grab: None,
            buttons: 0,
            touch_held: false,
            stalled: false,
            pending_press: false,
            clock_ms: 10_000,
            overlay_inbox: Vec::new(),
            app_inbox: Vec::new(),
        }
    }

    fn on_ring(&self, (x, y): (i32, i32)) -> bool {
        let (bx, by, size) = BUBBLE;
        let in_box = (bx..bx + size).contains(&x) && (by..by + size).contains(&y);
        let in_hole = (bx + BAND..bx + size - BAND).contains(&x)
            && (by + BAND..by + size - BAND).contains(&y);
        in_box && !in_hole
    }

    /// The client's commit — buffered on the wire until a flush rides.
    fn commit(&mut self, empty: bool) {
        self.wire = Some(!empty);
    }

    /// A flushed commit plus a sync roundtrip: the compositor
    /// processes the commit before it answers the sync, then its
    /// loop pass reads the input fd.
    fn sync(&mut self) {
        if let Some(rings) = self.wire.take() {
            self.applied = rings;
        }
        if std::mem::take(&mut self.pending_press) {
            self.read_button(true);
        }
    }

    fn blocked(&self) -> bool {
        self.touch_held || self.buttons > 0
    }

    fn hit(&self) -> Focus {
        if self.applied && self.on_ring(self.cursor) {
            Focus::Overlay
        } else {
            Focus::App
        }
    }

    fn deliver(&mut self, to: Focus, down: bool) {
        let event = (down, self.clock_ms);
        match to {
            Focus::Overlay => self.overlay_inbox.push(event),
            Focus::App => self.app_inbox.push(event),
        }
    }

    /// A button event as the compositor reads it off the input fd.
    fn read_button(&mut self, down: bool) {
        if down {
            if !self.blocked() {
                self.focus = self.hit();
            }
            self.grab = Some(self.focus);
            self.buttons += 1;
            self.deliver(self.focus, true);
        } else {
            self.buttons = self.buttons.saturating_sub(1);
            let holder = self.grab.take().unwrap_or(self.focus);
            self.deliver(holder, false);
            if !self.blocked() {
                self.focus = self.hit();
            }
        }
    }

    /// The player's write lands on the compositor's input fd.
    fn button(&mut self, down: bool) {
        if self.stalled && down {
            self.pending_press = true;
        } else {
            self.read_button(down);
        }
    }

    fn motion(&mut self, x: i32, y: i32) {
        self.cursor = (x, y);
        if !self.blocked() {
            self.focus = self.hit();
        }
    }

    fn advance(&mut self, ms: u32) {
        self.clock_ms = self.clock_ms.wrapping_add(ms);
    }
}

/// The player's drain over one schedule, step by step — the same
/// order `commands::player` performs on the real wire.
struct Player {
    seat: Seat,
    pass_through: bool,
    echo_window: Option<(u32, u32)>,
}

impl Player {
    fn new(seat: Seat) -> Self {
        Self {
            seat,
            pass_through: false,
            echo_window: None,
        }
    }

    fn press(&mut self) {
        let stamp = self.seat.clock_ms;
        self.echo_window = Some(echo_window_opens(stamp));
        self.seat.button(true);
    }

    fn play(&mut self, steps: &[Step]) {
        for step in steps {
            match *step {
                Step::OpenWindow => {
                    self.seat.commit(true);
                    self.pass_through = true;
                    self.seat.sync();
                }
                Step::PressHere(..) => self.press(),
                Step::PressAt(x, y) => {
                    self.seat.motion(x, y);
                    self.press();
                }
                Step::Motion(x, y) => self.seat.motion(x, y),
                Step::Settle => self
                    .seat
                    .advance(u32::try_from(PRESS_SETTLE_MS).unwrap_or(u32::MAX)),
                Step::CloseWindow => {
                    self.seat.commit(false);
                    self.seat.sync();
                    self.pass_through = false;
                }
                Step::Release => {
                    let stamp = self.seat.clock_ms;
                    let window = self.echo_window.unwrap_or((0, 0));
                    self.echo_window = Some(echo_window_closes(window, stamp));
                    self.seat.button(false);
                }
            }
        }
    }

    /// The overlay reads its inbox at its dispatch — the production
    /// laws decide every event, and an undropped press arms a replay.
    fn arms(&self) -> usize {
        self.seat
            .overlay_inbox
            .iter()
            .filter(|&&(down, stamp)| {
                let dropped = echo_verdict(self.pass_through, true, down)
                    || echo_identity(self.echo_window, stamp);
                down && !dropped
            })
            .count()
    }
}

fn click() -> Vec<PointerReplay> {
    vec![
        PointerReplay::PressHere(ON_RING.0, ON_RING.1),
        PointerReplay::Release,
    ]
}

#[test]
fn schedule_a_click_carries_no_motion() {
    let steps = schedule(&click(), false).expect("a closed gesture schedules");
    assert_eq!(
        steps,
        vec![
            Step::OpenWindow,
            Step::PressHere(ON_RING.0, ON_RING.1),
            Step::Settle,
            Step::CloseWindow,
            Step::Release,
        ],
        "the region is applied empty, the button lands in place, the region returns, the release follows"
    );
}

#[test]
fn schedule_a_click_whose_pointer_moved_aims() {
    let steps = schedule(&click(), true).expect("a closed gesture schedules");
    assert_eq!(steps[1], Step::PressAt(ON_RING.0, ON_RING.1));
    assert_eq!(
        steps.len(),
        5,
        "the aim replaces the in-place press, it adds no step"
    );
}

#[test]
fn schedule_a_drag_walks_its_motions() {
    let gesture = vec![
        PointerReplay::Press(10, 20),
        PointerReplay::Motion(30, 40),
        PointerReplay::Motion(50, 60),
        PointerReplay::Release,
    ];
    assert_eq!(
        schedule(&gesture, false),
        Some(vec![
            Step::OpenWindow,
            Step::PressAt(10, 20),
            Step::Motion(30, 40),
            Step::Motion(50, 60),
            Step::Settle,
            Step::CloseWindow,
            Step::Release,
        ]),
        "a gesture born on the touchscreen rides the aim"
    );
    let mut drag_from_pointer = click();
    drag_from_pointer.insert(1, PointerReplay::Motion(200, 240));
    assert_eq!(
        schedule(&drag_from_pointer, false),
        Some(vec![
            Step::OpenWindow,
            Step::PressAt(ON_RING.0, ON_RING.1),
            Step::Motion(200, 240),
            Step::Settle,
            Step::CloseWindow,
            Step::Release,
        ]),
        "the pointer's own drag keeps the aimed press the reverse-drag report validated, then \
         walks"
    );
}

#[test]
fn schedule_refuses_every_half_gesture() {
    let press = PointerReplay::Press(1, 2);
    let motion = PointerReplay::Motion(3, 4);
    let release = PointerReplay::Release;
    for shape in [
        vec![],
        vec![press],
        vec![release],
        vec![motion, release],
        vec![press, release, motion],
        vec![press, press, release],
        vec![press, release, release],
    ] {
        assert_eq!(
            schedule(&shape, false),
            None,
            "{shape:?} is not a closed gesture and must never ride the wire"
        );
    }
}

#[test]
fn echo_identity_reads_the_window_with_wrapping_stamps() {
    assert!(!echo_identity(None, 42), "no window, no echo");
    let opened = echo_window_opens(1_000);
    let window = Some(opened);
    assert_eq!(window, Some((995, 1_005)));
    for stamp in [994_u32, 1_006] {
        assert!(
            !echo_identity(window, stamp),
            "{stamp} is outside the window"
        );
    }
    for stamp in [995_u32, 997, 1_000, 1_005] {
        assert!(echo_identity(window, stamp), "{stamp} is inside the window");
    }
    let closed = Some(echo_window_closes(opened, 1_020));
    assert_eq!(closed, Some((995, 1_025)));
    assert!(echo_identity(closed, 1_023));
    assert!(!echo_identity(closed, 1_030));
    // The stamp wraps every 49.7 days; a window across the wrap
    // still matches the stamps that follow it.
    let across = Some(echo_window_opens(u32::MAX - 2));
    assert_eq!(across, Some((u32::MAX - 7, 2)));
    for stamp in [u32::MAX - 7, u32::MAX, 0, 2] {
        assert!(
            echo_identity(across, stamp),
            "{stamp} is inside the wrapping window"
        );
    }
    for stamp in [u32::MAX - 8, 3] {
        assert!(
            !echo_identity(across, stamp),
            "{stamp} is outside the wrapping window"
        );
    }
}

#[test]
fn wait_expired_names_the_patience() {
    assert!(!wait_expired(0));
    assert!(!wait_expired(WAIT_MAX_MS - 1));
    assert!(wait_expired(WAIT_MAX_MS));
    assert!(wait_expired(WAIT_MAX_MS + 1));
}

#[test]
fn model_a_click_lands_in_the_app_and_the_focus_comes_home() {
    let mut player = Player::new(Seat::new());
    let before = player.seat.cursor;
    player.play(&schedule(&click(), false).unwrap());
    assert_eq!(
        player.seat.app_inbox,
        vec![(true, 10_000), (false, 10_000 + 15)],
        "the app below receives the press and, past the settle, the release"
    );
    assert!(player.seat.overlay_inbox.is_empty(), "nothing echoes home");
    assert_eq!(
        player.seat.cursor, before,
        "a click never moves the pointer"
    );
    assert_eq!(
        player.seat.focus,
        Focus::Overlay,
        "the release itself hands the focus back to the ring"
    );
    assert_eq!(player.arms(), 0);
    assert!(!player.pass_through, "the window closed");
    assert!(player.seat.applied, "the rings stand again");
}

#[test]
fn model_a_drag_lands_whole_and_ends_where_the_gesture_did() {
    let mut gesture = click();
    gesture.insert(1, PointerReplay::Motion(300, 240));
    let mut player = Player::new(Seat::new());
    player.play(&schedule(&gesture, false).unwrap());
    assert_eq!(player.seat.app_inbox.len(), 2, "one press, one release");
    assert_eq!(player.seat.cursor, (300, 240));
    assert_eq!(
        player.seat.focus,
        Focus::App,
        "the pointer ended off the ring: the app keeps the focus it earned"
    );
    assert_eq!(player.arms(), 0);
}

#[test]
fn model_the_old_order_is_the_control_that_echoes() {
    // The order the owner's desktop froze on: the empty commit
    // written but never flushed (the ring region still applied),
    // the press, the release, then the restore.
    let mut seat = Seat::new();
    seat.commit(true);
    seat.button(true);
    seat.advance(15);
    seat.button(false);
    seat.commit(false);
    seat.sync();
    let mut player = Player::new(seat);
    // The dispatch runs after the drain: the window flag is already
    // down, exactly as the player's loop reads it.
    player.pass_through = false;
    assert_eq!(
        player.seat.app_inbox.len(),
        0,
        "the app never saw the click"
    );
    assert_eq!(
        player.seat.overlay_inbox.len(),
        2,
        "the overlay was handed its own press and release"
    );
    assert_eq!(player.arms(), 1, "the echo arms another gesture: the loop");
}

#[test]
fn model_the_stamp_identity_nets_the_old_order() {
    // The same wrong order, with the stamp window the player records
    // around its own injection: the echo is recognized and dropped.
    let mut seat = Seat::new();
    seat.commit(true);
    let window = echo_window_opens(seat.clock_ms);
    seat.button(true);
    seat.advance(15);
    let window = echo_window_closes(window, seat.clock_ms);
    seat.button(false);
    seat.commit(false);
    seat.sync();
    let player = Player {
        seat,
        pass_through: false,
        echo_window: Some(window),
    };
    assert_eq!(
        player.arms(),
        0,
        "the echo carries the injection's own stamp"
    );
}

#[test]
fn model_a_stalled_compositor_cannot_re_arm() {
    // The compositor reads the region commit before the press: the
    // press meets the RESTORED ring region and echoes home. The
    // schedule's order cannot rule this out (two fds, no wire order)
    // — the stamp identity does.
    let mut seat = Seat::new();
    seat.stalled = true;
    let mut player = Player::new(seat);
    player.play(&schedule(&click(), false).unwrap());
    assert_eq!(
        player.seat.overlay_inbox,
        vec![(true, 10_015), (false, 10_015)],
        "the press echoed once it was finally read, after the restore, and the \
         release followed the grab it opened"
    );
    assert!(
        player.seat.app_inbox.is_empty(),
        "the click the compositor mis-ordered never reached the app: a lost click, \
         never a loop"
    );
    assert_eq!(player.arms(), 0, "the echo is recognized by its stamp");
}

#[test]
fn model_a_frozen_focus_echoes_and_the_stamp_drops_it() {
    // kwin freezes the pointer focus while a touch is held: the
    // empty region cannot move the focus off the overlay, so the
    // press echoes. (The quiet lane keeps the player from playing
    // while a bubble key is held at all; this row is the net behind
    // that law.)
    let mut seat = Seat::new();
    seat.touch_held = true;
    let mut player = Player::new(seat);
    player.play(&schedule(&click(), false).unwrap());
    assert_eq!(
        player.seat.overlay_inbox.len(),
        2,
        "press and release both echo home"
    );
    assert_eq!(player.arms(), 0);
}

#[test]
fn model_the_loop_terminates_on_every_seat() {
    // The whole lane as a loop: every press the overlay does NOT drop
    // arms a new gesture, which plays again. On a healthy seat, a
    // stalled seat, and a frozen seat, exactly one gesture plays.
    for seat in [
        Seat::new(),
        {
            let mut s = Seat::new();
            s.stalled = true;
            s
        },
        {
            let mut s = Seat::new();
            s.touch_held = true;
            s
        },
    ] {
        let mut player = Player::new(seat);
        let mut played = 0_usize;
        let mut queue = vec![click()];
        while let Some(gesture) = queue.pop() {
            played += 1;
            assert!(played <= 4, "the lane loops: {played} gestures played");
            player.play(&schedule(&gesture, false).unwrap());
            let arms = player.arms();
            player.seat.overlay_inbox.clear();
            for _ in 0..arms {
                queue.push(click());
            }
        }
        assert_eq!(played, 1, "one real gesture, one synthetic gesture");
    }
}

/// night-oQs-1: the echo ruler wraps like the kernel's own millisecond
/// stamps instead of saturating. 49.7 days of uptime once pinned every
/// stamp to u32::MAX and blinded the echo window.
#[test]
fn the_echo_clock_wraps_instead_of_saturating() {
    use crate::inject::ms_u32;
    assert_eq!(ms_u32(0), 0);
    assert_eq!(
        ms_u32(u64::from(u32::MAX)),
        u32::MAX,
        "the last ms before the wrap"
    );
    assert_eq!(
        ms_u32(u64::from(u32::MAX) + 1),
        0,
        "the wrap is the kernel's own"
    );
    let past = u64::from(u32::MAX) + 5;
    assert_eq!(ms_u32(past), 4);
    // The identity window survives a stamp taken past the wrap: the
    // comparator is wrap-aware, and the stamp now wraps with it.
    let start = ms_u32(past);
    let end = ms_u32(past + 2);
    assert!(echo_identity(Some((start, end)), start + 1));
    assert!(!echo_identity(Some((start, end)), start + 3));
}
