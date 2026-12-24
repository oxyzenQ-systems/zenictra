<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# audit — night-cybergym-5 (2026-12-24)

## The realtime slot law, the release-synced frame, and the edit-key rows

### The gap

The owner's asks, as the night received them, with the evidence
each one carried:

- **The multitouch ceiling (5 fingers, then failure).** The
  browser test page proved it live: bubbles 1 through 5 held
  their touches, the 6th key's press failed, and the terminal
  printed the reason in full — `the touch for '8' failed: slot 7
  is outside the virtual touchscreen's slots (0..=5)`. NOT a
  kernel limit, NOT KDE, NOT hardware: `on.rs` sized the virtual
  touchscreen to the bubble count at boot (6 bubbles, 6 slots),
  and every bubble the set-master added mid-session pushed its
  slot past the declared band. The same root cause sat under the
  realtime complaint ("a live add needs an off/on reload") — the
  inject lane already reads the live config, but the DEVICE had
  no slot for the new bubble to press.
- **The drag glitch.** The window's contents tore while it moved.
  The kesetrum fix (night-cybergym-4) had paced the repaints, but
  a pace is not a synchronization: the scene attached ONE wl_shm
  buffer every commit and rewrote it on the next repaint, so the
  compositor's read could share bytes with the renderer's write.
  The `wl_buffer.release` event was dispatched into an empty impl.
- **The auto-close.** A click outside the panel, or an unmoved
  press on the panel's own body, resolved the window — the owner's
  law: only the window's own buttons close it.
- **The manager's shape.** The 50-pill domain manager and the
  edit-bubble-keys door replaced by the owner's redesign: one
  `edit-key-N: <key>` row per live bubble, the row's click the
  ARM, the typed key the verdict — with a 3-second confirm delay
  so an arrow word ("left") is never mistaken for a free key
  mid-word, an invalid input rejected both ways (the terminal's
  verbose line AND the row blinking red until a correct input),
  and the arrows typeable as words or pressable as keys.
- **The frame's face.** The dashes header retired for two "Q"
  glyphs; the height resizable (height ONLY, never the width); the
  labels the owner drew (`canvas-screen-autodetect`,
  `remove-colors`, `cut-corner-squareCyber45deg`).

### The design (each law landed as its own commit)

- **The realtime slot law (a58aad9).** The touchscreen arms
  `keys::DOMAIN_SIZE` (50) slots at `on` time — the law's own
  ceiling, the config's own cap, the wire and the law unable to
  drift. A live-added bubble owns its slot on the very keydown;
  the anti-tornado lift-all holds its one-report law at the
  ceiling (the writer's frame buffer grew 64 -> 104 events — the
  old law would have torn on exactly the 50-slot lift, caught by
  the new mtouch pin before it ever reached a device).
- **The release-synced double buffering (6a69c0a).** A pool of
  draw slots (two minimum, four at the growth cap): a repaint
  acquires the first FREE slot (a buffer whose `wl_buffer.release`
  has come back), marks it busy at the attach, and the release
  event frees it again. The renderer never rewrites pixels the
  compositor may still be reading; a compositor that withholds
  releases grows the set to the cap and then degrades to reuse —
  never a hang. The free-slot policy is a pure function pinned by
  the tests.
- **The frame laws (5326cb0).** The only-button law (an outside
  press or an unmoved body press is swallowed — the window
  resolves on its own verbs alone); the two-Q header (a Q glyph at
  each corner of the grey grip strip, the whole row still the drag
  handle); the height-only resize (a press on the bottom-edge
  strip, the bottom edge following the finger inside a
  240..=900 band clamped to the output, the width fixed, the
  height session-only); and the label renames the owner drew.
- **The edit-key rows (ad505f9).** One row per live bubble; the
  click arms the row; while armed, the typing owns the keyboard
  (a new lane ahead of inject and rebind, either mode); letters
  append and wait out the 3-second confirm, digits/symbols/arrows
  settle on the press; the pure judge (`edit_input_judge`) binds a
  free domain key (character or arrow word) and refuses a
  stranger, a taken key, or the target's own key — the refusal
  prints its words in the player's terminal AND stands the row's
  red blink (the tick flips the phase at 400 ms) until a correct
  input lands. The poll wakes on the lane's own deadline; the
  rebind rides the layout queue every other edit rides. The
  retired estate: the domain-pill manager and the keys door (the
  rows ARE the keys lane — an arm is explicit intent); the proof
  battery's pinned pixels moved with the owner's new vertical
  order (save-setup first, the float door alone beneath it).

### The seal question, answered with proof

The owner's own file, reconstructed byte-for-byte from the
terminal paste (the whole-file sha256 matched `sha256sum`
exactly — the reconstruction is proven byte-exact):

- `sha256sum` of the WHOLE file:
  `936feb6a591862f2d59718ae6605d1009b884290af57759affcd23b34fe0b8c9`
- the seal line: `fef21395cc84a144f0b632f28332aa09e91869306ca9d621a3874506eede6544`
- sha256 of the 37 lines ABOVE the seal:
  `fef21395cc84a144f0b632f28332aa09e91869306ca9d621a3874506eede6544`
  — **equal**.

The hash differs BY DESIGN: the seal covers every byte ABOVE the
`hash-sha256` line; `sha256sum` covers the whole file INCLUDING
the seal line itself. A line cannot contain its own hash (that
would be a fixed point of sha256 — cryptographically impossible),
so the two numbers can never meet. Hand-verify any time with:

    head -n 37 ~/.config/zenictra/zenictra.toml | sha256sum

(the seal's own line number; the file's header comment carries the
same law in the owner's own words).

### Verification (what is proven, and by what)

- **Unit lane (the pure laws):** 304 tests green at the final
  commit — the judge's every law (binds, arrow words, the typo,
  the taken key, the same key), the row surface (one row per
  bubble, the live buffer in brackets, the blink flag at both
  phases), the battery's pinned pixels, the lane classifier's
  armed cases, the height band (clamped, even, width-fixed,
  origin-anchored, chrome-intact at the floor), the free-slot
  policy, the 50-slot lift-all inside the writer's buffer law,
  and the whole suite that pinned the estate before this night.
- **The seal:** proven above with the owner's own bytes.
- **The fixture-mode law (the audit's own find):** the settings
  fixtures now plant at 0600 — a bare `std::fs::write` inherited
  the process umask, so under a umask of 002 the fixture landed
  0664 and the loader's own permission fence refused it before the
  law under test ever ran (three red pins on a clean checkout).
  The suite is green under umask 002 and 022 alike; the fence is
  untouched, the fixtures model the file it was written for.
- **The device lane (honest limits):** the sandbox has no
  /dev/uinput, no seat, no compositor — the uinput frames, the
  Wayland release events, the drag, the blink, and the touch
  behavior are pinned by the pure tests and the code paths that
  carry them, and remain the owner's live run to confirm
  (`zenictra on`, drag the window, click a row, type a key, hold
  ten keys). The proof battery (pr_edit.py) carries the same laws
  into CI's KVM lane with the moved row pixels.
- **Local gates:** `build.sh check-all -q` and
  `gate-keepers.sh` green (fmt, clippy -D warnings, the test
  suite, the permission/SPDX/language/manifest gates).
- **Benchmark:** skipped — this change carries no rendering-cost
  law (the repaint cost per frame is unchanged; the double
  buffer adds one slot selection, O(4)); the repo's benchmark
  estate is the CI supermassive lane, which runs on the push.
