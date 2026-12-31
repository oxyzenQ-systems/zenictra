// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The press laws, pure — the verdict, the grab offset, the hit test, the arrow kinds and the gesture cadence.

/// The edit lane's pointer law, pure — the half the scene tests pin
/// without a compositor (night-masterclass-2). A press is judged from
/// three facts only: whether a bubble is carried, which bubble (if
/// any) is selected, and which bubble (if any) sits under the pointer.
/// There is NO clock in the law: night-masterclass-1 judged a carry
/// by two presses inside 500 ms, and on the owner's desktop the
/// verdicts were "press a bubble first" (the rebind arrived after the
/// window) and carries that never followed — a timed gesture is a
/// gesture a human loses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Press {
    /// The selection becomes the given bubble (`None` = the empty
    /// scene was pressed: the selection clears).
    Select(Option<crate::keys::Key>),
    /// The pressed bubble IS the selection: it attaches to the
    /// pointer. A second press on an already-selected bubble is the
    /// attach, however long the owner took between the two.
    Attach,
    /// A bubble is carried: this press parks it where the pointer is.
    Drop,
}

/// One press's verdict — see [`Press`].
pub fn press_verdict(
    carrying: bool,
    selected: Option<crate::keys::Key>,
    hit: Option<crate::keys::Key>,
) -> Press {
    if carrying {
        Press::Drop
    } else if hit.is_some() && hit == selected {
        Press::Attach
    } else {
        Press::Select(hit)
    }
}

// The release law while a bubble is carried
// (night-masterzen-2): the release ALWAYS settles the carry where
// it stands. The carry exists ONLY while the button is held — no
// attach-without-hold, ever (the retired double-click lane's
// free-cursor follow was the owner's tornado; see the Carry doc).
// The law lives in the pointer dispatch's release arm — a plain
// comment here because it documents a behavior, not an item.

/// The grab offset: where the pointer holds the bubble, in the
/// bubble's own frame (pointer minus top-left). The carry keeps it
/// for its whole life — the bubble never snaps to center itself under
/// the pointer (night-masterclass-1 centered it on attach, which moved
/// every bubble by the distance between the press and its center: the
/// "small jump" the owner saw on every grab). Pure.
pub fn grab_offset(px: i32, py: i32, bubble_x: i32, bubble_y: i32) -> (i32, i32) {
    (px - bubble_x, py - bubble_y)
}

/// The carried bubble's top-left for a pointer position and its grab
/// offset, clamped on screen. Pure.
pub fn carry_pos(
    px: i32,
    py: i32,
    offset_x: i32,
    offset_y: i32,
    width: i32,
    height: i32,
    size: i32,
) -> (i32, i32) {
    clamp_pos(px - offset_x, py - offset_y, width, height, size)
}

/// The completed carries queue: the edit lane's only output. `(key,
/// x, y)` — the bubble's key and the top-left corner it settled at.
/// The caller persists them.
pub type Drops = Vec<(crate::keys::Key, i32, i32)>;

/// The grab's hit-test: the topmost bubble under the pointer, or
/// none. Later bubbles paint on top, so the search walks the list
/// backwards. Pure — the scene tests pin it.
pub fn hit_test(
    bubbles: &[crate::config::Bubble],
    size: i32,
    px: i32,
    py: i32,
) -> Option<crate::keys::Key> {
    bubbles
        .iter()
        .rev()
        .find(|b| px >= b.x && px < b.x + size && py >= b.y && py < b.y + size)
        .map(|b| b.key)
}

/// Clamp a bubble's top-left corner into an output of `width` x
/// `height`: a bubble never parks past the edge. The carry's clamp
/// and the initial placement share the law. Pure.
pub fn clamp_pos(x: i32, y: i32, width: i32, height: i32, size: i32) -> (i32, i32) {
    (
        x.clamp(0, (width - size).max(0)),
        y.clamp(0, (height - size).max(0)),
    )
}

/// The arrow a bubble injects, as the font's drawing kind — `None`
/// for a pointer bubble. The bridge lives here because the fuzz
/// include law keeps font.rs crate-import-free (the harnesses
/// compile it standalone).
pub(super) fn arrow_kind(
    inject: crate::config::BubbleInject,
) -> Option<crate::overlay::font::ArrowKind> {
    use crate::config::BubbleInject as B;
    use crate::overlay::font::ArrowKind;
    match inject {
        B::Pointer => None,
        B::ArrowUp => Some(ArrowKind::Up),
        B::ArrowDown => Some(ArrowKind::Down),
        B::ArrowLeft => Some(ArrowKind::Left),
        B::ArrowRight => Some(ArrowKind::Right),
    }
}

/// An ARROW KEY's own glyph kind (night-cybergym-3: an arrow-keyed
/// bubble paints its key's arrow — the key IS the arrow button).
/// The same fuzz-include bridge as [`arrow_kind`].
pub(super) fn arrow_kind_of(arrow: crate::keys::Arrow) -> crate::overlay::font::ArrowKind {
    use crate::overlay::font::ArrowKind;
    match arrow {
        crate::keys::Arrow::Up => ArrowKind::Up,
        crate::keys::Arrow::Down => ArrowKind::Down,
        crate::keys::Arrow::Left => ArrowKind::Left,
        crate::keys::Arrow::Right => ArrowKind::Right,
    }
}

/// The click law's center: the bubble is a circle of `size` px; the
/// click lands at its CENTER, not its top-left corner — the owner
/// aims with the visible circle (the X button lived at the center's
/// right, the corner click missed it by up to half the bubble;
/// night-masterclass-1's money fix). Pure, pinned by the tests.
pub fn click_center(x: i32, y: i32, size: i32) -> (i32, i32) {
    // Saturating (night-oQs-1): a config coordinate may legally be any
    // non-negative i32, and i32::MAX + size / 2 overflowed in a debug
    // build; the saturating sum keeps the point off every real bubble
    // instead of panicking on the press.
    (x.saturating_add(size / 2), y.saturating_add(size / 2))
}

/// One play-mode pointer replay (night-masterzen-1): the pass-through
/// lane. A real gesture that landed on a bubble's ring is replayed on
/// the virtual pointer while the overlay's input region is
/// temporarily empty — the app below receives the click (or the
/// drag, motion for motion) it aimed at. Since night-cybergym-18 the
/// lane rides the pure schedule (`overlay::pass_through`): the empty
/// region is APPLIED before the press, the region RETURNS before the
/// release, and a click carries no motion of its own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PointerReplay {
    /// The button went down at (x, y) somewhere the pointer was not:
    /// the gesture was born on the touchscreen, so the synthetic
    /// press aims there first.
    Press(i32, i32),
    /// The button went down at (x, y) where the pointer already
    /// stood (the mouse's own gesture): the synthetic press lands in
    /// place — no aim, no motion, nothing tugs the cursor. A gesture
    /// that waited for a quiet lane still aims (the pointer may have
    /// moved since); the schedule decides.
    PressHere(i32, i32),
    /// The pointer moved while the button was down: the synthetic
    /// walk (the same pure aim the drag law rides).
    Motion(i32, i32),
    /// The button came up: the synthetic release, after the region
    /// returned (the app below holds the implicit grab until it
    /// lands).
    Release,
}

/// Which surface handed the button lane its event
/// (night-cybergym-18): the mouse's pointer, or the touchscreen's
/// adopted finger. The replay lane presses in place only for the
/// pointer — a finger's position was never the pointer's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonOrigin {
    Pointer,
    Touch,
}

/// The edit gesture's window, whole milliseconds (night-masterzen-1,
/// the owner's ask: "3-4 right-clicks near a bubble"). Three presses
/// inside this window toggle the mode.
pub const GESTURE_WINDOW_MS: u64 = 1500;
/// The edit gesture's press count.
pub const GESTURE_CLICKS: usize = 3;

/// The edit gesture's pure law: push the fresh right-press time,
/// drop the entries older than the window, and fire exactly when the
/// count reaches [`GESTURE_CLICKS`] — firing clears the list, so the
/// fourth click of a happy hand never double-toggles. Pure over the
/// press list and the clock's reading, pinned by the scene tests.
pub fn right_cadence(presses: &mut std::collections::VecDeque<u64>, now_ms: u64) -> bool {
    while let Some(&first) = presses.front()
        && now_ms.saturating_sub(first) > GESTURE_WINDOW_MS
    {
        presses.pop_front();
    }
    presses.push_back(now_ms);
    if presses.len() >= GESTURE_CLICKS {
        presses.clear();
        return true;
    }
    false
}
