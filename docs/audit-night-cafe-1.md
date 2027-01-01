<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cafe-1 audit (2026-12-28)

The owner's ask, as the night received it: prepare the close-LTS pass
- refresh the stale config example against the latest file (and say
out loud that the file is local first, sealed, never an import
format), make the set-master window's gradient follow the picked
theme or custom color, give the window's border a slow ambient life,
make the finger cursor dynamic (the hand only over a button), and
AUDIT FIRST whether the multitouch "collision" the owner feels in a
MOBA on Waydroid is zenictra's or the platform's - "document
zenictra's limits honestly". Every number below was printed by a
test that actually ran.

## 1. The multitouch audit: where the collision can and cannot live

**The owner's shape.** A MOBA on Waydroid: `a, w, d, s` for the hero's
movement, `i, o, k` for attack and skills - "clicked together they
still collide and the play feels stiff".

**zenictra's wire, read end to end.** Every touch bubble owns one
slot on the virtual touchscreen (MT protocol B, the evdev contract
every real touchscreen speaks). A keydown writes ONE complete frame
on that slot - `ABS_MT_SLOT i`, a fresh `ABS_MT_TRACKING_ID`, the
pinned position, and `BTN_TOUCH 1` only when the screen was empty;
the keyup writes ONE frame on the same slot - the slot, the inactive
marker `-1`, and `BTN_TOUCH 0` only when the last finger lifts. The
book that decides the button edges is a 64-bit mask of active slots,
the identity a monotonic wheel; nothing in the press or the lift
path reads or writes another slot's state. Two held keys are two
frames on two slots with two identities - by construction, not by
luck.

**What is proven, and by what.**

- Live, on the evdev node: the click battery reads the virtual
  touchscreen back and pins `'a'` down + `'w'` down as two
  simultaneous touches with exactly one `BTN_TOUCH 1`, and `'a'` up
  lifting its own slot alone (the README's multitouch law).
- Pure, over any interleaving (this audit's instrument,
  `test/mtouch_tests.rs`): the owner's exact seven-key shape - the
  movement four and the skill three held together, lifted in a
  shuffled order - produces fourteen frames, each naming ONE slot,
  the button rising once and falling once, seven distinct tracking
  ids. And the two-key shape in both lift orders: the first finger's
  lift never lowers the button while the second stands.

**The verdict.** zenictra's wire is independent. Two keys held
together are two fingers on the kernel's own multitouch protocol,
whichever order they arrive and leave in. The collision the owner
feels is not born on this wire. Where it can live, named honestly:

1. **The host keyboard's rollover.** A physical keyboard reports only
   so many keys at once; many report six, and some key clusters
   ghost (a third key registers that was never pressed, or a pressed
   key never arrives) under combinations like `w + a + i`. A keydown
   the keyboard never sent, the eBPF tap never hears and the bubble
   never lights. The check is the owner's own overlay: a held key
   whose bubble does not light never reached the kernel.
2. **The game's own gesture law.** A virtual joystick - the MOBA's
   move pad - tracks ONE pointer, the first finger that lands on it;
   a second finger on the same pad is ignored, and the pad follows
   whichever finger it adopted until that finger lifts. Two bubbles
   over one joystick can never be "two directions at once" - on a
   phone, two fingers on the pad behave the same way. The shape the
   wire produces is the phone's own: one finger on the pad, others
   on the skill buttons; a held move finger plus skill taps is
   exactly what a phone does.
3. **Waydroid's Android InputReader.** It carries its own per-device
   pointer ceiling and its own reading of the protocol; zenictra
   declares fifty slots and speaks protocol B whole, and what the
   reader does past its ceiling is its law (the multitouch module's
   header has named this since the lane landed). This audit ran in a
   sandbox with no Android seat: the reader's ceiling was not
   measured here, and nothing below claims it was.

**What the owner can check in one minute.** In the game, hold `w`
and tap `i`: if the skill fires while the hero keeps moving, the
wire is whole and the joystick's one-pointer law explains the
`a` + `w` case. If a held bubble does not light, the keyboard never
sent the key. If both light and the game drops one, the drop is the
reader's or the game's, and the evdev node is the next thing to read
(`evtest` on the virtual touchscreen while the combo is held).

## 2. The moves that landed

- **The example refreshed** (`assets/zenictra.toml.example`): the
  full settings row set as the product writes it, the legacy gradient
  lanes named, the local-first law at the top.
- **The dynamic cursor** (`src/overlay/scene/cursor.rs`): the hand
  only over the open window's own controls, the arrow over the black;
  judged once per crossed pixel, requested only on a change.
- **The ambient window light** (`window_backdrop.rs` `ambient_ink`):
  the backdrop's ink is the live color at the backdrop's 30%
  luminance; the ramp rebuilt once per color and cached per ink.
- **The window border's ambient life**
  (`src/overlay/scene/window_rim.rs`): the rim rests in the live
  color's dark twin and one crest of the live color walks it
  clockwise from the front top-left corner, one turn every twelve
  seconds, on the player's slowest tick (80 ms); nothing ticks while
  the window is closed, every tick repaints the window into the
  out-buffer and the diff engine uploads the rim's moved cells alone.
  night-cybergym-3's permanent-grey law is retired by the owner's
  word; three old grey-rim pins were rewritten with the retired law
  named in each. Pinned: the corners' positions on the perimeter,
  the crest's weights, the mixes, and the paint (the rim differs
  between two phases, the motion on the band alone, the live color
  under the crest, the old grey gone).
