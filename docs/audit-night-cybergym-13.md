<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cybergym-13 — the audit record

The owner's asks, one night, translated: verify the precision for
real ("verify complete precision works or gimmick ... proof/buktikan
100% works real biar tidak gimmick"); depth-audit the oxyzenQ-77ADC
multitouch engine and harden it so a blank/no-touch state can never
breed a ghost touch ("total hardening if blank no touch don't make
ghost touch"); delete the four opening animations except the
black-hole birth and build ONE masterclass branding opening; give the
set-master window and the bubbles four synchronized bubble-and-button
animations, the default the scarce one, placed below
canvas-screen-autodetect, applied realtime on the click; and align
the CLI surfaces and the repo structure with the mature zyntralium
reference.

## The lanes, in landing order

| Commit | Lane |
| --- | --- |
| 1 | the precision re-measured live, the ghost-touch hardening pin |
| 2 | the four ambient openings deleted, the brand flash born |
| 3 | the bubble animation's four doors, the sheet row, the realtime seam |
| 4 | the docs sync — this audit, the changelog, README, the ledger |

## The evidence, ask by ask

### The precision — measured, not claimed

The owner's question was whether the engine's precision is real or a
gimmick. The answer is the test's own output, re-run on this sandbox
on this night:

```
$ cargo test --locked the_engine_profiles -- --nocapture

tail        median      p99        max      cpu/wait
floor  1us   55592 ns   75404 ns    82832 ns    6425 ns
balance       139 ns     322 ns      350 ns   68018 ns
adaptive      142 ns     303 ns      489 ns  149017 ns
lowlat 600     138 ns     563 ns      629 ns  548138 ns
```

The law the table pins is exact: the raw scheduler wake lands a
median **55.6 µs late** on this kernel (Linux 5.10, CFS, a shared
two-core sandbox), and every engine profile lands **~140 ns late** —
the clock-read granularity itself. The spin tail is not a marketing
row: it is a ~400× tightening measured on the same clock the engine
reads, and the CPU price of each profile is printed beside it
(balance ~68 µs per wait, adaptive ~149 µs, low-latency ~548 µs).
The pinned tests
(`the_engine_profiles_buy_their_precision_measured`,
`the_engine_profiles_retune_the_live_tail_deterministically`,
`the_precise_wait_never_lands_early`,
`the_precise_wait_lands_microsecond_tight`) all passed in the same
run. Nothing to fix; the engine is at peak. The one-command rerun and
the reading guide are in [ENGINE.md](ENGINE.md).

### The multitouch audit — independent slots, no ghost touch

The engine was read end to end (`src/mtouch/mod.rs`) against the
owner's two asks.

**Independent/isolated slots.** Every bubble owns exactly one
protocol-B slot at a fixed position for the session; a keydown plants
a fresh tracking id on that slot (no motion frame, no swipe, no aim
jump), a keyup resets it to the kernel's inactive marker. The device
arms the 50-key domain's ceiling at `on` time, so a live-added bubble
owns its slot on its first press. Slots never share state: the only
cross-slot fact is BTN_TOUCH, which flips on the first touch down and
the last touch up — and that edge is derived from the MASK, never a
separate count.

**No ghost touch from a blank state.** The book is a per-slot contact
MASK (`mask_press` / `mask_lift`), not a count: a press on an active
slot keeps one bit and never re-edges, a lift of an inactive slot is
a no-op, and `lift_all` always sweeps (the whole book drops atomically
whatever it read). The new pin
`a_blank_screen_never_raises_btn_touch` walks all 50 slots: a blank
book never emits a button edge; each press edges exactly once, lifts
back to blank, and the second lift of the same slot is the ghost
no-op; and the whole-book sweep over an empty estate never writes a
`BTN_TOUCH 1`. The verdict: no hardening gap exists — the mask book
already closed the ghost-contact class the old count book bred
(night-cybergym-8), and the blank-state law is now pinned rather than
implied. No re-architecture (the owner's "skip if peak" law).

### The openings — four deleted, one mastered

The owner's verdict on the five doors was exact: only the black-hole
birth was real; the four ambient modes painted nothing. They are
deleted whole — the lensing dust, the accretion trail, the
constellation reveal, the zenith breath, their clocks, their state,
their paint, and their tests. The set is now TWO doors:

- **brand-flash** (the default, night-cybergym-13): the masterclass
  opening. `oxyzenQ-systems` paints at the canvas's exact center —
  ONLY the `Q` in the brand purple #A855F7, every other glyph white —
  as large as the output allows: the glyph is 7 rows, so the scale
  is 16 at the 112 px cap the owner named ("bisa sampai 112px"), and
  a narrow output scales down so the whole word always fits (90% of
  the width is the budget). The timeline is the owner's words: a fast
  flash in over 180 ms (ease-out), a full-presence hold to 700 ms,
  then a slow ease to nothing at 2200 ms — and the bubbles paint on
  the very next frame. Any input skips it at once, the same law the
  birth rides; the word owns the canvas alone while it lives.
- **blackhole-birth** (the heritage): unchanged, byte-identical.

Pinned: `the_brand_flash_flashes_holds_and_fades_slow_to_nothing`
(the alpha law at 0, the flash bound, the hold, the fade's end),
`the_brand_word_paints_the_lone_q_in_the_brand_purple_and_the_rest_white`
(the only non-grey ink on the canvas is the brand purple; the
corners stay clear), `the_brand_word_caps_at_112_px_and_fits_a_narrow_output`
(the cap and the fit).

### The bubble animation — four doors, one clock

The owner's ask: four synchronized animations for every bubble and
every button focus, the default the most luxurious/scarce one,
placed below canvas-screen-autodetect, and a click that changes it
realtime — save-setup/close/turn-off never needed, no reload.

- **The row.** `bubble-animation:` rides BELOW the canvas presets and
  ABOVE the opening doors — exactly where the owner drew it. The
  four doors carry their file spellings; the saved one wears
  `[active]`; the click is the `SetMotion` action.
- **The realtime seam.** The sheet handler sets `settings.motion` and
  marks the store dirty on the very click; the next paint resolves
  the new motion, and the player's persist lane saves it (hash +
  verify) with every other sheet change. The verbose ledger names it
  old to new ("bubble animation aurora-lift -> ripple"). The session
  lanes carry it end to end (save and load), like theme, style,
  engine, and opening.
- **The four doors.** **aurora-lift** (the default, the scarce one):
  the pressed ink rides UP on a slow cosine arc — at the crest it
  stands three rows above the home box — and settles, wearing a soft
  aura ring that breathes with the lift (the owner's "naik turun kalo
  ditekan"). **ripple**: a thin ring expands from the pressed bubble
  and fades, over and over while the key holds. **pulse**: the rim
  and the fill breathe on a heartbeat beat (radius and brightness
  inside a pixel). **comet**: a bright highlight orbits the rim.
- **One clock, two surfaces.** The phase advances only while a gate
  key or a window cell is held (`motion_live`), the poll rides the
  16 ms frame pace, and every pressed bubble AND every pressed window
  cell read the same resolved frame — the owner's "synchronized"
  made literal. The home box never moves: the hit-test and the touch
  center stay honest; only the paint does.

Pinned: `the_press_motions_stay_in_their_lanes` (each lane's band, the
expanding ring, the still frame), `a_pressed_bubble_lifts_its_ink_and_the_release_lands_home`
(the crest carries the ink three rows up), and
`the_bubble_animation_row_rides_below_the_canvas_and_above_the_opening`
(the placement, the four doors, the [active] mark).

### The CLI and the repo structure — what was verified and what was not

- **`ebpf-prebuilt/` exists and is tracked.** `manifest.toml` and
  `zenictra-tap.o` are in the tree, blake3-pinned, and the parity
  gate enforces the pins. A checkout that lacks the directory is a
  stale checkout, not the repository's shape.
- **The CLI surfaces already ride the house style.** `-h/--help`,
  `-V/--version`, `sig`, and `doctor` open with the family banner and
  paint the brand purple (#A855F7) on every header, the calm grey
  (#8B8B8B) on every grammar token, and degrade byte-exact to plain
  text under a pipe or `NO_COLOR`. The family shape is one law.
- **The honest gap.** Byte-for-byte identity with the zyntralium
  reference could NOT be verified from this sandbox: the sibling
  repository is private and unreachable here. No claim of identity is
  made — the gap is named, and the owner can diff the two outputs on
  a machine that holds both checkouts.

## What was deliberately not done

- **The engine was not re-architected.** The audit found the
  multitouch lane at peak: independent slots, a mask book that cannot
  drift, an always-running sweep, and now a pinned blank-state law.
  The owner's "skip if peak" law held.
- **No version bump, no tag** — the owner's law; the changelog entry
  sits under [Unreleased].
- **The CI round is not claimed.** This night's work was verified
  locally (`cargo test --locked`: 364 passed, 0 failed;
  `cargo clippy --all-targets`: clean). The push and the CI watch are
  the owner's own lane from a machine that holds the push credential;
  this record does not claim a green it did not watch.
