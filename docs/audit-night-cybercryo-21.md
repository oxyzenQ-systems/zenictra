<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cybercryo-21 audit (2026-12-26)

The owner's ask, as the night received it: the precision law of
night-cybercryo-4 verified complete or named a gimmick — skip if at
peak — then four new rules for the set-master and the opening: the
fade is a bubble property alone; a new opening, `oqs-laser`, leads
the oQs word with a violet beam; the three typed lanes ride the
owner's corrected arm / judge / commit flow with a live debug
indicator, one yellow blink and the arrows on the keys grid; the
custom colors walk to fifty slots and the live dot wears its center
mark. Every number below was printed by a script, a test, or an
image that was actually looked at; what this sandbox could not
carry is named with its owner.

## 1. The precision law — verified, not re-cut

The night-cybercryo-4..18 record already carried the law to green:
every tracked `*.rs` under the 600-line cap, the warn flipped hard.
This round re-ran the instrument instead of re-cutting the tree:
`scripts/gates/check-loc.sh` reported 150 files, zero over — after
the round's own work had pushed two files past the cap and the law
caught them (section 2). Nothing in the law needed a change; it was
left at peak.

## 2. What landed

- **The fade's bubble-only scope.** The fade row (`fade+` /
  `fade-`, 0.3..=1.0) fades the bubbles alone. `render_scene` builds
  one chrome style at full opacity per frame — the set-master
  console, the floating window (rim, scrim, every cell, every
  label) and the opening's own ink read it; the bubbles keep the
  scene opacity. A 0.3 fade dims the world and never the controls
  that tune it. The window pins that assumed the old whole-scene
  scope were repinned at full opacity (the law changed; the pins
  follow the law).
- **The `oqs-laser` opening.** The third door beside `oQs` and
  `blackhole-birth`: a dim violet neon beam (`#7C3AED`, the brand
  hue dimmed) drops from the canvas's top-center to its bottom
  over 500 ms on an ease-in quadratic, a five-pixel head the eye
  follows; the word's own clock starts at the landing and
  `oxyzenQ-systems` flashes in exactly as the plain oQs opening
  paints it; the beam dims out over a 220 ms afterglow while the
  word holds. The enum's parse, spelling, landing banner and the
  sheet row follow (`oQs | oqs-laser | blackhole-birth`); the brand
  tick's end boundary is the longer total. The default stays `oQs`:
  the resource contract measures the default estate, and the laser
  door is a chosen one.
- **The typed lanes' arm / judge / commit flow.** One shared
  keyboard block serves the keys, session and color lanes; its
  verbs are one row the lane names. The debug indicator judges the
  buffer LIVE — on every stroke, every arrow press, every row
  selection, every layout change — and the commit verb lands the
  change only when it reads fine. The old `verify` button retired.
  Every wrong input blinks ONE muted yellow (`#B8992A`): the field's
  solid box and the debug row's own ink, the dark half painting the
  plain box and the letter ink. The red half of the old pair
  retired with the law. The taken key's word is the owner's
  spelling — `b is already use for key-2`, the owning row named.
- **The keys lane.** The grid gains the four arrow word cells
  (`left`, `up`, `down`, `right`); an arrow lands its whole word
  the way a physical arrow stroke does, and the strict grammar
  holds — a `$` on the physical row never lands. The digits row
  lost its stray second zero (the owner's trailing "10" counts the
  row; the domain has no `10` spelling). The key-x row is the
  lane's arm; `confirm` commits, `del` erases.
- **The session lane.** `add-session` arms the keyboard, the
  indicator judges the typed name live (`debug: duplicate name
  session found`), `save-session` commits the live layout under it,
  and `del-session` erases a wrong input — or, with nothing typed,
  deletes the active session. The 50-slot law stands
  (night-cybercryo-3).
- **The color lane.** `add-colors` arms the keyboard (`#`, `a`-`f`,
  `0`-`9`), the indicator judges a COMPLETE hex live (a prefix is a
  word in flight, never a wrong format), `save-colors` commits —
  the color applies realtime and its slot saves — and `del-colors`
  erases a wrong input or, with nothing typed, frees the active
  slot. `COLOR_SLOTS_MAX` walks from ten to fifty; the live color's
  mini box paints a center dot like the active swatch.
- **The round's own files under the cap.** The cell dispatcher
  grew past 600 lines with the typed lanes' arms: the keys, session
  and color arms (with the refusal and the live verdict) moved
  whole into `kbd_actions.rs`. Part two of the scene tests grew
  past it with the lane pins: the console face and the two gesture
  laws moved whole into a ninth seat. The round's own pins ride a
  seventh and an eighth seat, split at the typed-lane seam.

## 3. What was verified

- `./scripts/build.sh check-all -q` — exit 0 in ~12 s on a warm
  tree: `cargo fmt --check` clean, `cargo clippy --all-targets --
  -D warnings` clean, `cargo test --locked --bin zenictra` 418
  passed / 0 failed / 5 ignored (the three standing previews and
  the round's two new contact sheets). `cargo-audit` and
  `cargo-deny` are not installed in the sandbox and soft-skip —
  the Security Audit CI lane is their verdict.
- `bash scripts/gate-keepers.sh` — all sixteen sections passed
  after the pinned `b3sum` 1.8.7 was installed (the one red row the
  first run named; the digest tool is the prebuilt parity gate's
  own instrument).
- `scripts/gates/check-loc.sh` — 150 tracked `.rs` files, zero
  over the 600-line cap.
- `python3 scripts/proof/audit_keys.py` — exit 0: the written
  domain, the kernel filter, the kernel header and the face agree.
- The pins: the fade (a bubble at 0.3 beside a rim and a console
  at 1.0), the laser's clock endpoints and its beam-before-word
  paint order, the opening row's order and the `[active]` mark, the
  arrow cells and the strict filter, the verbs' dim laws per lane,
  the judge's words, the one-yellow blink on the field and the
  debug row, the digits row's count, the fifty-slot palette, the
  live dot's center mark.
- Two contact sheets RENDERED and LOOKED at: the laser's four
  frames (mid-drop, landed with the word flashing in, the word at
  hold, the standing world) and the three typed lanes as the
  window paints them (the keys lane scrolled to its grid with the
  yellow field and the lit debug row, the session lane, the color
  lane).

## 4. What was NOT verified here, stated

- **The compositor lanes.** The proof battery, the supermassive E2E
  and the resource contract need a display server and uinput; this
  sandbox has neither. CI's Proof, E2E and Resource-Contract lanes
  are their verdict — watched, not run.
- **The Kani and Miri lanes locally.** Kani is not installed here;
  the new seventh, eighth and ninth scene seats ride the CI miri
  lane's `overlay::scene::tests` filter (no trailing `::`, one seat
  covers the parts) — their interpreted verdict is CI's on this
  push.
- **The A/B benchmark.** The repo's perf instruments need the
  compositor lanes or are table-local; the 10-second A/B the
  discipline asks for ran as the before/after contact sheets above
  (the visual metric the owner named). The FPS band is CI's.

## 5. Residuals, reported and not cut

- The fade commit's message carries a stale round number (it was
  pushed as night-cybercryo-19 before the tree's latest seat,
  night-cybercryo-20, was read); the tree's labels were corrected
  in the next commit and history was never rewritten — the
  message stands as the record of the order the work landed in.
- The oQs-laser opening is a chosen door, never the default: its
  2700 ms total rides past the resource contract's ~2.6 s idle
  window, which measures the default `oQs` estate (2200 ms). An
  owner who picks the laser buys its half second.
- The session lane's `del-session` is one verb with two honest
  jobs (erase a wrong input, or delete the active session when
  nothing is typed); the dim law names the second. The owner's
  sketch names only the first; the second keeps the cleanup lane
  the window already owned.

## 6. Limits, stated

The round moved the fade's scope, one opening enum and its paint
and clock, the three typed lanes' verbs and their live judge, the
blink's palette (one color), the digits row's count, one slot cap
and one swatch mark. It moved no version, no tag, no key: the
domain stays the 50 keys, the guard's input discipline is
untouched, and every CI lane this sandbox cannot carry is named
above with its owner.
