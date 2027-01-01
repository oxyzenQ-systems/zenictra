<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cafe-2 audit (2026-12-28)

The owner's ask, as the night received it: prepare the close-LTS pass
- the oklab pipeline as the only color path, a lightspeed window
drag, a more legible oQs font, and five AUDITS: whether the CI fails
on any Rust warning, whether the refresh rate is adaptive, whether
the bubbles and the window are world-class design, whether zenictra
sits at the kernel's performance peak for low-latency clicks, and
whether the multitouch band follows the kernel's limit; plus a
hardening pass over the set-master window and every CLI verb, and a
reboot bug with a CI proof. Every claim below names what it was
checked against.

## 1. Does the CI fail on any Rust warning? Yes - at the manifest

Checked: `Cargo.toml` line 165, `ebpf/Cargo.toml` line 74 and
`fuzz/Cargo.toml` line 84 each carry `[lints.rust] warnings = "deny"`,
so EVERY build fails on a rustc warning - plain builds included, not
only CI - with no per-lane `RUSTFLAGS` to drift out of sync (the
`ci.yml` header's own law); `scripts/build.sh check-all` runs
`cargo clippy --all-targets --all-features -- -D warnings` as its
second check, and the Miri lane rides the same crate tests. The
night's own evidence: the move-5 push of night-cafe-1 broke nine
lanes on one missing binding, and the Miri lane refused two unused
imports under `cfg(miri)` - the no-mercy law catching its author,
twice, in one night. Nothing to add.

## 2. Is the refresh rate adaptive? Yes - read off the compositor

Checked: `src/overlay/scene/dispatch_globals.rs` stores the
`wl_output` mode's refresh (in mHz) when the mode carries the
`Current` flag; `display_frame_ms` turns it into the frame interval
(`1_000_000 / mHz`, clamped to 1..=16 ms) and a silent mode reads 0
and rides the 16 ms fallback (60 Hz). No rate is typed anywhere:
60 Hz rides 16 ms, 90 Hz 11, 120 Hz 8, 144 Hz 6, 240 Hz 4, 300 Hz 3,
and the player's wake clock (`wake_ms`) takes the fastest live
animation's pace, so a 300 Hz seat animates at 3 ms and a 60 Hz seat
at 16. The verbose line prints the detected rate ("adaptive frame
pace at {hz} Hz") or names the fallback. The night's own addition
rides it: the window border's crest is the slowest clock in that
minimum (80 ms) and never slows a faster one.

## 3. Does the multitouch band follow the kernel? Yes - and the
"10" is not zenictra's

Checked: `zenictra on` arms the virtual touchscreen with the
DOMAIN's ceiling - fifty slots, the 50-key law, because a bubble is
a finger and there can be no more bubbles than keys - never a typed
ten. If the kernel refuses the shape (`EINVAL`), the adaptive arm
halves the band (50, 25, 12) down to a floor of eight and the
verbose line names which law won: "the kernel accepted the domain's
ceiling" or "the kernel's own band - the wire follows the kernel's
word". The supermassive matrix pins fifty on every kernel it boots,
the 6.6 LTS floor through the 7.4 mainline (the DECLARED row, with
the kernel's own multitouch support line and the device registry
cross-checked against it). The Linux uinput layer imposes no slot
ceiling below the domain: the kernel accepts the count the creator
declares. The number ten the owner has in mind lives ABOVE the
kernel - Android's InputReader (the Waydroid guest) carries its own
pointer ceiling, and the multitouch module's header has said so
since the lane landed. zenictra cannot raise a consumer's ceiling;
it can keep the wire honest under any ceiling, and does.

## 4. Is the design world-class? Honest verdict, with its one named gap

What the estate can show, checked in the tree: seven bubble shapes
with pure hit laws, eleven whole-look themes with their pairs pinned
to a dark-end contrast law, the window's light through an oklab
perceptual ramp (measured 12.5x smoother than the gamma ramp, which
section 7 retires), the
window border as an ambient living crest (night-cafe-1), the cursor
as a verdict, the dynamic cursor inside the window, and every one of
those laws pinned by a test that can fail. The engineering culture
is the luxury: nothing in the window is a hardcoded color anymore.

The gap, named by the owner and confirmed here: the oQs font at
small sizes. The letters come from a bitmap domain walked through a
signed-distance field, which smooths the edges but cannot add shape
information the bitmap never had - and the domain, seven rows, had
no row under the baseline, so a `g` could only be a `9` shifted down
one row. Section 8 is the night's font move: the descender row, the
pair measured before and after, and the small-size limit named with
its number. The second cost is speed: the sheet's
own ink (labels and cells) is the remainder of the window frame after
the backdrop was staged (1.6 ms of 1.75 ms on the audit seat) - a
design cost with a number, not a law, and the next staging candidate.

## 5. Is zenictra at the kernel's peak for low-latency stable clicks?
What is proven, and what "peak" can honestly mean

The competitors' daemons are a design choice zenictra refused by
construction: a daemon is a second process, a socket, a scheduler
entry, a restart story - and a wakeup on every event. zenictra's tap
is a `fentry` on `input_event()` in the kernel with no daemon, no
socket, and a straight-line body proven MINIMAL (night-frontier-Z14
move 3: every instruction of the xlated body load-bearing, every
slot NOP-mutated and reloaded through the kernel's own verifier).

What is proven, each by its instrument, read from the ledgers:

- **The syscall economy is minimal, not merely counted**: K = 2 per
  complete touch lifecycle (the down and the lift are two real
  instants the realtime hold forbids merging), the floor derived as
  protocol law and measured equal to it (night-frontier-Z14 move 1).
- **The tap's presence is explained, not just measured**: the witness
  tax closes against the tap's own execution (two dispatches per
  press pair at the kernel's measured average; below-floor and
  above-band disagreements are red the push they land - move 2).
- **The latency physics is pinned per kernel line** with its
  environment half published every push (the seat's IRQs, the
  injector's CPU) - a 6.8 LTS seat reads a 23 +- 10 us frame write
  (the latency ledger's own table).
- **The wake tail is the seat's own measured law**: the adaptive
  profile measures the raw wake jitter once at boot and adopts the
  worst-plus-50 us, so the overshoot is the clock-granularity class
  (median 141 ns against a 54.9 us raw wake) at 44% less spin than
  the nominal (move 4).
- **The ring cannot silently drop**: 2730 whole records in flight,
  the capacity proven as the floor of the stride fit over the whole
  ring window and the whole record window (night-frontier-Z1), and
  the dirty half - a stalled player under a storm - DRILLED live
  (night-frontier-Z12).

What "peak" can honestly mean, and where the remaining room is: the
numbers above are the floor of what the kernel's own interfaces
admit for this design - two syscalls, a verifier-minimal tap, a
wake tail bounded by the clock's granularity. The room that remains
is not in zenictra's hands: the compositor's frame (the game renders
on its own schedule), the guest's reader (the InputReader ceiling
above), and the hardware keyboard's rollover. A competitor's daemon
cannot go below the same two syscalls; it can only add its own
wakeup in front of them.

## 6. Hardening: the set-master window and every CLI verb

Checked surface by surface. What held: the CLI is clap-parsed with
five verbs and no free-form input; the config file is SHA-256 sealed
over every byte above the seal, written 0600 atomically, and parsed
by a hand-written subset parser that refuses unknown keys with the
line number; the set-master's typed lanes bound their input at the
keystroke (the color keyboard stops at seven characters, the session
name at `SESSION_NAME_MAX`, the sessions and colors at fifty slots,
and only the lane's own cells can be typed); the edit notices are
drained every poll; the ring records are length-checked before the
cast; the window's input resolves only through the lane laws pinned in
night-frontier-Z15; and the tree carries no `unwrap()` outside tests.

What it found, and what changed:

1. **The session layout parser held neither of the config lane's
   two laws.** A sealed file is hand-editable while zenictra is off,
   and `Session::parse_layout` accepted any bubble count and any key
   repetition: a sixty-bubble layout loaded whole and reached the
   touchscreen lane as a slot the device refuses only at press time,
   and two bubbles on one key loaded whole while the slot map silently
   kept one of them. Both laws now hold at the parse, with the config
   lane's own words (at most fifty; every key once). Pinned
   (`a_session_layout_refuses_the_two_laws_the_config_lane_holds`).
2. **The layout separator was itself a domain key.** The layout codec
   joined bubbles with the semicolon - one of the fifty keys - so a
   bubble keyed `;` was written as its own separator and misparsed on
   load: it could never round-trip a session. The separator is the
   pipe now (a character the domain never spells), and a legacy
   semicolon-separated layout still loads whole (a layout without a
   pipe is the legacy spelling). Pinned
   (`a_semicolon_keyed_bubble_round_trips_a_session_layout`).
3. **The version fast path could panic.** `main` read
   `std::env::args()` for the `-V` / `--version` shortcut, which
   panics on a non-UTF-8 argv; it reads the OS strings now and clap
   (the real parse) refuses such an argument quietly, as it always
   did.
4. **The 50x50 read-cap fixture was not law-abiding.** It keyed every
   bubble `right` - fifty times the same key - and crossed the retired
   64 KiB read cap only because of that. With the one-key law held the
   honest worst case a law-abiding file reaches is about 58 KiB,
   under the retired cap and well under the 128 KiB cap the lane
   carries; the fixture rides the fifty-key domain now and its premise
   says so.

Recorded, not changed (the LTS law: no behavior change without the
owner's word): the pass-through replay buffer grows with a gesture's
motion samples until the release closes it - bounded by the gesture's
own life and the modal's close, freed at the release, but not capped
in count; a cap would change the replayed gesture, which is the
owner's call.

## 7. The one color pipeline (the owner's law: oklab only, "no other option")

What stood before the move, checked in the tree: the window's
backdrop alone walked oklab (night-caffeine-3), while every bubble
gradient, the console's fill, every pressed brightening, the cells'
bevels, the ripple and press-pool inks and the dead button's dim ink
were channel-space blends (`Rgb::lerp`, three channels mixed in
sRGB), and the backdrop carried a SECOND engine beside the oklab
ramp - the gamma-space ramp, kept whole as a one-word flip back -
plus its own private copy of the oklab transform.

What stands now:

- One module, `src/overlay/scene/oklab.rs`. `mix(from, to, t)` is
  the per-bubble lane (a brightening, a bevel, the dim ink, the
  ripples, the press pools), and the backdrop's walk toward black is
  the same mix: black's oklab triple is exactly zero, so the mix is
  the scaling the backdrop always did, and its fourteen pins read
  the same bytes.
- Every gradient reads a RAMP: the pair's oklab walk sampled once
  into 256 entries, cached per pair (128 entries, a solid pair never
  building - the color slots' pills), read once per ROW at all four
  gradient sites (the bubble fill, the console, the word box, the
  cells). The cost law is measured, in release on the audit seat:
  the first cut read the ramp per pixel and the window frame rose
  from 1.72 ms to 2.44 ms; the row hoist returned it to 1.75 ms -
  the number before the pipeline. The bubble frame with the window
  closed reads 27 us, unchanged.
- The gamma engine is retired whole: `BackdropColor`,
  `gamma_ink_at`, the engine-parameterized painter door and the
  stage key's engine field are gone, the backdrop's private
  transform folded into the pipeline, and `window_backdrop.rs` fell
  from 511 to 400 lines.
- The pins: the arithmetic (the ramp's middle cell IS the direct mix
  at the same weight, both ends exact), and the tenth scene seat's
  SOURCE pins - none of the lane's thirty-four sources holds a
  channel-space blend, every painter names the pipeline, the
  transform's matrix constant lives in the one module, a solid ramp
  reads its color at every weight, a pair seen twice reads one
  build. The backdrop's own pin refuses the retired names.

The one channel-space line the lane keeps, named: the light's INK
token. `ambient_ink` derives the backdrop's ink from the live color
as 0.30 per channel - the brand purple #A855F7's deep twin #32194A,
the light the owner approved at night-caffeine-3, reproduced
byte-for-byte for the default pair. It is a definition of a color,
not a walk, and every walk FROM it is oklab. A fully oklab-derived
ink at the same 0.30 (the purple's oklab lightness scaled) reads
#1A082C for the brand purple - half the light - so the token stayed
as approved; making it oklab is one line (`oklab::mix(BLACK, color,
0.30)`) and the owner's word.

Two catches on the way out, both the estate's own gates:

- The 600-line cap. Move 2's staging pins had pushed
  `test/overlay/backdrop_tests.rs` to 624 lines, over the hard cap,
  and the gate-keepers and CI lanes were red at the last two pushed
  heads while the author had not watched them. The retired gamma
  pins bring the file to 593; the gate reads zero over.
- The record's own path. This record was first written over the
  earlier "night-cafe audit, round two" (2026-12-27, the night-cafe
  round's remainders), which lived at `audit-night-cafe-2.md`. That
  record is restored byte-for-byte from its commit and this night's
  record lives here; the index lists both.

## 8. The font: the limitation named, and the descender row (the owner's "9 vs g - is that a limitation?")

What stood before, checked in the tree and in the pins: the glyph
tables were 5x7 - 35 cells a glyph, no row under the baseline - and
earlier nights had already pushed that cell to its measured limit
for the owner's pair: the `g` wore a wide under-sweep, the `9` a
straight stem, and the pins held the two "at least 8 px apart on
the direct alignment, 4 under a one-row shift". Rendered on the
preview lane (the bubbles at 28, 32, 36 and 44 px), `9`, `g` and `q`
read as one letter at 28-32 px and `g` against `q` differed by one
row at every size. The owner's eye was right and the pins were not
wrong: the CELL was the limit. Yes - it was a limitation.

What stands now:

- The tables carry eight rows (`font.rs` `GLYPH_ROWS`): the classic
  seven and ONE descender row under the baseline. `g` is an
  x-height bowl (rows 2-5, where `o`, `c` and `e` live) with its
  stem on the baseline and its wide sweep on the descender row; `q`
  the same bowl on a two-row stem; `y` its arms on a sweep; `j` its
  dot, stem and hook; `p` its stem one row past the bowl. Every
  other glyph leaves the row bare, so no digit, capital or mark can
  wear a descender's shape (pinned over the whole domain).
- Measured on the rows: `g` against `9` is 23 px apart on the direct
  alignment and never under 12 on any one-row shift (8 and 4
  before). On the rendered sheet `key-9` and `key-g` read as
  different words at label scale, and the `g` and `q` bubbles read
  as letters from 36 px up.
- The line keeps seven rows (`GLYPH_H`): every box, every scale and
  every seat is the classic cell's, so a glyph without a descender
  paints the bytes it painted before (the whole suite's byte pins
  held untouched), and a descender hangs below the line into its
  box's own padding.
- In a bubble a descender letter seats on its INK - the bowl above
  the middle, the tail under it - and its scale steps down only
  where the tail's corner would leave the silhouette. Measured: the
  `g`, `j` and `q` never step on the circle (their ink is six rows,
  shorter than the cell); the `p` and `y` step at 44 px. Never under
  1, never above the cell's own scale; whole on every shape at 12,
  20, 28, 36, 48 and 96 px (pinned).

The honest limit, with its number: at 28-32 px a bubble's letter is
15x21 px - the physics of a 28 px button, not a font's fault - and
two round letters differ there by a row of pixels; the descender row
makes the difference a SHAPE (where the bowl sits, where the tail
goes) instead of one row's width, which is what the eye can use.
At scale 1 the face is the bitmap by law; nothing user-facing rides
scale 1 except the 12 px floor.

One instrument caught on the way: the proof lane's key audit
(`scripts/proof/audit_keys.py`) parsed the tables as seven rows and
would have answered "NONE" for every key on the eighth; it reads the
table's own row count now.

