// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The config mutations (night-cybercryo-3, the 600-LOC split): the
//! defaults and the live edit surface moved whole from
//! config/mod.rs — default_config and its canvas-scaled sibling, the
//! bubble lookups, the position/console/window setters, the add and
//! remove lanes, the rebind and arrow retarget. One concern one
//! file: mod.rs owns the types, this file owns the mutations.

use super::*;

impl Config {
    /// The default layout — the four-button row the first run
    /// plants (night-cybermaster-7, the owner's law: a fresh setup
    /// uses the keys `a`, `b`, `c`, `d`, not the arrows). Each bubble is
    /// keyed by its own letter and is a POINTER bubble — the touch
    /// at its center, the default a character key carries
    /// ([`crate::config::default_inject_for`]) — so the fresh pad
    /// reads as four letter buttons the owner drags, rebinds, or
    /// retargets into a real arrow button (the retarget lane below).
    /// Four letters of the 50-key domain are spent on purpose; the
    /// other 46 stay free for the owner's binds. A pointer bubble is
    /// one deleted `inject` line away. The owner drags the pad to
    /// its real home (and the drag-save writes the result back).
    ///
    /// History, so the law is not re-litigated by accident: the
    /// arrow-keyed square (night-cybergym-3) replaced an older
    /// w/a/s/d pad; the owner's later word (night-cybermaster-7)
    /// replaced the square with this row. An install that still
    /// carries the arrow square is simply no longer PRISTINE
    /// ([`Self::layout_is_pristine`]): it keeps its layout as
    /// written and is never re-scaled or rewritten by this default.
    pub fn default_config() -> Self {
        Self {
            // The console parks in the reserved top-right corner
            // until the owner drags it (night-masterzen-3).
            console: None,
            // The window stands at the canvas's center until the
            // owner drags its header grip (night-cybergym-3).
            window: None,
            // A horizontal row on the 1920x1200 base canvas, the
            // 110 px pitch the earlier pad used; every bubble whole
            // on screen down to the 640x480 canvas floor (the
            // proportion tests pin it).
            bubbles: vec![
                Bubble {
                    key: Key::Char('a'),
                    x: 120,
                    y: 560,
                    inject: BubbleInject::Pointer,
                },
                Bubble {
                    key: Key::Char('b'),
                    x: 230,
                    y: 560,
                    inject: BubbleInject::Pointer,
                },
                Bubble {
                    key: Key::Char('c'),
                    x: 340,
                    y: 560,
                    inject: BubbleInject::Pointer,
                },
                Bubble {
                    key: Key::Char('d'),
                    x: 450,
                    y: 560,
                    inject: BubbleInject::Pointer,
                },
            ],
        }
    }

    /// The default layout for a canvas (night-masterzen-3): the
    /// default row below the canvas's center, proportionally spaced —
    /// the same pad `default_config` plants for
    /// [`crate::settings::DEFAULT_CANVAS`], scaled to the canvas.
    /// A bigger canvas spreads the pad out instead of parking it in
    /// the 1200-tall corner; the owner drags it to its real home and
    /// the drag-save writes the result back. Pure; the config tests
    /// pin the base identity, the proportion and the reach — every
    /// bubble whole on screen, whatever the canvas.
    pub fn default_config_for(canvas: (u32, u32)) -> Self {
        let mut config = Self::default_config();
        let (w, h) = (i64::from(canvas.0), i64::from(canvas.1));
        let (base_w, base_h) = crate::settings::DEFAULT_CANVAS;
        let scale = |x: i32, y: i32| -> (i32, i32) {
            let x = i32::try_from(x as i64 * w / i64::from(base_w)).unwrap_or(x);
            let y = i32::try_from(y as i64 * h / i64::from(base_h)).unwrap_or(y);
            (x, y)
        };
        for bubble in &mut config.bubbles {
            let (x, y) = scale(bubble.x, bubble.y);
            bubble.x = x;
            bubble.y = y;
        }
        config
    }

    /// The canvas the compositor's LIVE output names
    /// (night-cybermaster-5): `Some(WxH)` when the configured output
    /// reads inside the canvas grammar (`settings_enums::parse_canvas`
    /// — the one law, at least 640x480), `None` when it does not. A
    /// compositor that has named no output yet (a silent seat, a
    /// headless leg) is no canvas to space a layout for; the caller
    /// falls back to the file's stored canvas. Pure.
    pub fn canvas_for_output(width: i32, height: i32) -> Option<(u32, u32)> {
        crate::settings::parse_canvas(&format!("{width}x{height}")).ok()
    }

    /// True while the layout is PRISTINE — exactly the pad the
    /// default plants, bubble for bubble, the shape a first run and
    /// `config-setup-new` both plant. A pristine pad has never been
    /// the owner's arrangement: it still follows the panel.
    pub fn layout_is_pristine(&self) -> bool {
        self.bubbles == Self::default_config().bubbles
    }

    /// The estate a PRISTINE layout takes for `canvas`
    /// (night-cybermaster-5, the owner's law: zenictra is adaptive,
    /// nothing about the screen size is switched by hand). The
    /// planted pad is spaced for the base 1920x1200; on a panel of
    /// another size it follows the panel the moment the output is
    /// known. `Some` only when the layout IS pristine and the canvas
    /// is another — a bubble the owner moved is the owner's truth
    /// and never re-scales, and the base canvas rewrites nothing.
    /// Pure; the config tests pin every verdict.
    pub fn pristine_for(&self, canvas: (u32, u32)) -> Option<Self> {
        if !self.layout_is_pristine() || canvas == crate::settings::DEFAULT_CANVAS {
            return None;
        }
        Some(Self::default_config_for(canvas))
    }

    /// The bubble a keycode's key maps to, if any. The player's
    /// hot path: one linear scan over at most 50 entries.
    pub fn bubble_for_key(&self, key: Key) -> Option<&Bubble> {
        self.bubbles.iter().find(|b| b.key == key)
    }

    /// The bubble a keycode's key maps to, mutably (the carry lane
    /// moves the live copy before the save).
    pub fn bubble_for_key_mut(&mut self, key: Key) -> Option<&mut Bubble> {
        self.bubbles.iter_mut().find(|b| b.key == key)
    }

    /// The bubble's touch slot (oQs-ZADC, night-cyberblade-2):
    /// the bubble's ORDER in the list is its multitouch identity —
    /// slot i is bubble i, one touch slot per bubble on the virtual
    /// touchscreen. The order is stable for the session's life (a
    /// rebind swaps the letter in place, a carry keeps the position —
    /// neither moves a bubble in the list), so the slot the player
    /// reads here never drifts from the device's slots.
    pub fn slot_for_key(&self, key: Key) -> Option<usize> {
        self.bubbles.iter().position(|b| b.key == key)
    }

    /// Move one bubble and remember it — the carry-drop write. The
    /// caller saves (a carry drop is exactly one save).
    pub fn set_position(&mut self, key: Key, x: i32, y: i32) -> bool {
        match self.bubble_for_key_mut(key) {
            Some(bubble) => {
                bubble.x = x;
                bubble.y = y;
                true
            }
            None => false,
        }
    }

    /// Park the console bubble and remember it — the console carry's
    /// drop write (night-masterzen-3). The caller saves (a console
    /// drop is exactly one save, the same lane a bubble drop rides).
    pub fn set_console(&mut self, x: i32, y: i32) {
        self.console = Some((x, y));
    }

    /// Park the oQs-control window and remember it — the header
    /// grip's drop write (night-cybergym-3, the drag-by-header law).
    /// The caller saves (a window park is exactly one save, the same
    /// lane a console drop rides).
    pub fn set_window(&mut self, x: i32, y: i32) {
        self.window = Some((x, y));
    }

    /// Add one bubble (the add lane, the deferred lanes gone live:
    /// the owner's ask — "user can add upto 50 key or delete upto
    /// 0"). The key must be free (every key maps to one bubble) and
    /// the list under the 50-key law; a refusal names both laws.
    /// The caller saves (an add is exactly one save, the immediate
    /// lane the del lane also rides).
    pub fn add_bubble(&mut self, bubble: Bubble) -> Result<(), ConfigError> {
        if self.bubbles.len() >= MAX_BUBBLES {
            return Err(ConfigError::Validate(format!(
                "{} bubbles — the ceiling is {MAX_BUBBLES} (the owner's spec)",
                self.bubbles.len()
            )));
        }
        if self.slot_for_key(bubble.key).is_some() {
            return Err(ConfigError::Validate(format!(
                "key '{}' is already bound — every key maps to ONE bubble",
                bubble.key
            )));
        }
        self.bubbles.push(bubble);
        Ok(())
    }

    /// Remove one bubble (the del lane): true when the key was in
    /// the list. The caller saves.
    pub fn remove_bubble(&mut self, key: Key) -> bool {
        let before = self.bubbles.len();
        self.bubbles.retain(|b| b.key != key);
        self.bubbles.len() != before
    }

    /// Swap the whole layout (the sessions browser's load lane): a
    /// named session's bubbles become THE config's bubbles — the
    /// load's own law, validated against the same bands a parsed
    /// file answers (the 50-key law, the key uniqueness). A refusal
    /// names the law it broke; the caller keeps the old layout then.
    pub fn set_layout(&mut self, bubbles: Vec<Bubble>) -> Result<(), ConfigError> {
        if bubbles.len() > MAX_BUBBLES {
            return Err(ConfigError::Validate(format!(
                "{} bubbles — the ceiling is {MAX_BUBBLES} (the owner's spec)",
                bubbles.len()
            )));
        }
        let mut seen = std::collections::BTreeSet::new();
        for bubble in &bubbles {
            if !seen.insert(bubble.key) {
                return Err(ConfigError::Validate(format!(
                    "key '{}' rides two bubbles — every key maps to ONE bubble",
                    bubble.key
                )));
            }
        }
        self.bubbles = bubbles;
        Ok(())
    }

    /// Rebind one bubble to a new key (the edit mode's rebind lane,
    /// night-masterclass-1): the bubble keyed `from` becomes keyed
    /// `to` — the same box, the same inject, the new key's glyph. A
    /// collision refuses honestly (another bubble already answers
    /// to `to`: every key maps to ONE bubble, the validation law);
    /// a same-key rebind is a no-op refusal the caller prints
    /// before ever calling here. The caller saves.
    pub fn rebind(&mut self, from: Key, to: Key) -> Result<(), ConfigError> {
        if from == to {
            return Err(ConfigError::Validate(format!(
                "bubble '{from}' already answers to '{to}'"
            )));
        }
        if self.bubble_for_key(to).is_some() {
            return Err(ConfigError::Validate(format!(
                "key '{to}' is already bound — every key maps to ONE bubble; rebind the \
                 other bubble first or pick a free key"
            )));
        }
        match self.bubble_for_key_mut(from) {
            Some(bubble) => {
                bubble.key = to;
                Ok(())
            }
            None => Err(ConfigError::Validate(format!(
                "bubble '{from}' is not in this configuration"
            ))),
        }
    }

    /// Retarget one bubble to an arrow key (night-cybergym-3, the
    /// owner's arrow lane): the bubble keyed `from` BECOMES the
    /// arrow button — key and inject both the named arrow, the icon
    /// the arrow's glyph, the function the real arrow event ("press
    /// the right arrow on the selected bubble and it is the
    /// right-arrow button now"). The default pad owns only the
    /// letters a, b, c and d (night-cybermaster-7): every other key of
    /// the 50-key domain answers nobody on a fresh install but the
    /// owner. A collision refuses honestly (another bubble already
    /// owns that arrow key). The caller saves.
    pub fn retarget_arrow(&mut self, from: Key, arrow: Arrow) -> Result<(), ConfigError> {
        let to = Key::Arrow(arrow);
        if from == to {
            return Err(ConfigError::Validate(format!(
                "bubble '{from}' is already the {arrow} arrow button"
            )));
        }
        if self.bubble_for_key(to).is_some() {
            return Err(ConfigError::Validate(format!(
                "the {arrow} arrow key is already bound — every key maps to ONE bubble; \
                 rebind the other bubble first"
            )));
        }
        match self.bubble_for_key_mut(from) {
            Some(bubble) => {
                bubble.key = to;
                bubble.inject = inject_for_arrow(arrow);
                Ok(())
            }
            None => Err(ConfigError::Validate(format!(
                "bubble '{from}' is not in this configuration"
            ))),
        }
    }
}
