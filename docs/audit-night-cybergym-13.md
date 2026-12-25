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

### The CLI and the repo structure — verified, then closed byte-for-byte

- **`ebpf-prebuilt/` exists and is tracked.** `manifest.toml` and
  `zenictra-tap.o` are in the tree, blake3-pinned, and the parity
  gate enforces the pins. A checkout that lacks the directory is a
  stale checkout, not the repository's shape.
- **The CLI surfaces ride the family banner and palette** — and the
  first pass could not reach the reference: the sibling repository
  was unreachable from that sandbox, so no claim of identity was
  made. **The continuation below closed the gap for real** — a later
  sandbox reached BOTH checkouts, and the parity is now pinned
  byte-for-byte: the sig depth rows column-aligned (column 22), the
  help reference on the sibling's grammar end to end, and the
  doctor on the sibling's full shape (interpunct banner, aligned
  BUILD block, token-tier verdicts, inline-fix Warnings).
- **`-V/--version` was already style-identical** field-for-field
  (name, tagline, Build, Build-time, Signature, Depth-matrix,
  Copyright, License, Source); the one content difference is the
  sibling's `commit-sig=verified` token, which an unsigned Track-A
  commit honestly cannot carry.

## What was deliberately not done

- **The engine was not re-architected.** The audit found the
  multitouch lane at peak: independent slots, a mask book that cannot
  drift, an always-running sweep, and now a pinned blank-state law.
  The owner's "skip if peak" law held.
- **No version bump, no tag** — the owner's law; the changelog entry
  sits under [Unreleased].
- **The first pass's local verification** (`cargo test --locked`:
  364 passed, 0 failed; `cargo clippy --all-targets`: clean) stood
  on its own; the push and the CI watch belong to the continuation
  below, which holds the credential.

## The continuation — the parity closed, byte-for-byte (2026-12-25, later the same night)

A fresh sandbox reached BOTH checkouts (the zyntralium reference
cloned side by side with zenictra, both built with the same pinned
1.98.1 toolchain), and the owner's "identical end to end byte to
byte" mandate was answered with a real side-by-side diff — both
binaries run, both surfaces captured plain and under a truecolor
pty, every SGR vocabulary compared. What the diff found, and what
was done:

- **`sig` — one space of drift.** The depth rows padded the joined
  D-id-and-name to column 21 while the sibling renders
  `D{i} {name:<18} {status}` (column 22). The pad moved to 22; the
  six rows now align column-for-column with the sibling
  (`D0 runtime-identity   pass` in both). A new pin walks all six
  rows and holds the column law.
- **`-h/--help` — the grammar realigned.** Usage:/Examples: now
  touch their first content line (the old blank line after each
  header is gone), the top-level Examples ride bare green commands,
  the verb descriptions move to the sibling's four-space column,
  the annotated example pairs (`# note` + command) render inside
  the blocks at the same four spaces, Global options: touches its
  rows and lands its description column at 19 (the sibling's
  flag_row law), and the reference ENDS on its last content line —
  the license footer and the bare-invocation note are retired (the
  version report owns both license doors, as in the sibling). Five
  new pins hold the grammar.
- **`doctor` — the full sibling shape.** The banner carries the `·
  doctor` interpunct with one blank line after; the BUILD block
  leads with the flavor/lane verdict — FULL-LIFE plus the stamped
  eBPF lane — then seven compile-time facts (Build, Version,
  Commit, Variant, Built, Rustc, Profile); build.rs newly stamps
  the rustc version, the profile mode, and the real opt-level from
  cargo's own env, and the eBPF lane from the stage that ran; every
  fact row renders through the new `field()` two-space/eleven-
  column law; the categorical verdicts tier their bold TOKEN
  (YES/NO, never a whole line); the cautions close in the
  `Warnings:` block with `!` bullets whose fix advice rides inline.
  The provenance rows moved off the doctor — the version report
  and `sig` own them there too. The exit law stays zenictra's own
  deliberate contract (1 when any check fails) with its tail line
  naming the reason — the sibling answers 0 on the same facts, a
  behavioral difference kept on purpose. Fourteen new pins hold
  the shape (banner, build block, field law, token tiers, warnings
  law, root downgrade, tap states, and four stamp pins).
- **The color lane, compared under a truecolor pty.** Both binaries
  carry the identical SGR vocabulary on the shared classes — bold
  purple banner `1;38;2;168;85;247`, bold green FULL-LIFE
  `1;38;2;80;250;123`, bold-yellow Warnings `1;38;2;255;235;60`
  (the same six spans), bold-red error tokens — and both degrade
  byte-exact to plain under `NO_COLOR`/pipe.
- **The watch.** The continuation holds the push credential: three
  micro-commits pushed to origin main (the sig column, the help
  grammar, the doctor), each riding the full local gate
  (`build.sh check-all -q`: fmt, clippy -D warnings, the suite —
  381 passed, 0 failed at the head), and the CI round was watched
  on the pushed head.
- **The watch's catch — the supermassive idle probe, re-grounded.**
  The first pass's CI was never watched, and it was red: the
  Supermassive lane had failed since f1e4eae (run 288 onward), the
  failing probe "the idle pair is a clean frame (no flicker)". The
  root cause is the motion law itself working as the owner specced:
  the harness's keydown-only presses leave every key HELD, a held
  key now animates ("naik turun kalo ditekan"), and 10218 px of
  intended motion read as flicker. The probe now releases the keys
  first, takes a fresh post-release reference, and demands two
  shots of the truly idle screen be identical — the same no-flicker
  contract, measured under the new law honestly (a held key is not
  an idle screen).
- **The watch's second catch — the Miri round.** The interpreter
  lane was ALSO red since f1e4eae (run 291, never watched), and the
  new watch's own doctor pins joined it: under Miri the runtime
  color gate answers true (the raw failure dumps carry
  1;38;2;168;85;247 spans), so the doctor render that read the gate
  itself broke its byte pins — the render now takes the color
  decision as its parameter (the help reference's own pure-function
  law; the dispatcher owns the gate). And the first pass's paint
  test planted its bubble at (100, 100) — native-only geometry that
  went out of bounds on the interpreter's 160x90 twin canvas — the
  bubble now plants at (20, 24), box, scan window, and crest ring
  inside both canvases, clear of the console's reserved corner.
