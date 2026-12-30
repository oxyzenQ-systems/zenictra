<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cybermaster-5 — the audit record (2026-12-30)

The owner's asks, as the night received them: (1) verify that the
whole works with complete precision, honestly - proof, not a
gimmick - and leave what is already at its peak alone; (2) the
tool-chain probe: a test commit first, and if a commit carries the
harness vendor's attribution line it must be disabled and probed
again before anything lands on `main`; (3) a last revision of the
oQs-control window's content - the laser theme named `laser`, fewer
gap lines, the canvas row an indicator alone, the wording made
professional; (4) a question to answer at the end, from the owner's
own run of v80.0.0-alpha.1 through a ranked PUBG match to a chicken
dinner (9/10): scope held, the aim swept, fire pressed - "sometimes
it fires, sometimes not". Every claim below names what it was
checked against.

## 0. The session check, the tool-chain and the trailer gate

A fresh sandbox: the repository cloned at the owner's `1364b48`
(`--depth=1`, `main` only), the owner's identity set,
`commit.gpgsign` false, the fine-grained credential stored once in
`~/.secret` (mode 600) and read at use time by a repository-local
credential helper - never echoed, never in a remote URL, never in a
tracked file; the token's repository permissions read back
`push: true`, and a `push --dry-run` authenticated against the
receive endpoint. The `.gitignore` law read whole: nine of nine
patterns present, no secret-shaped file staged. The toolchain the
sandbox lacked was installed and pinned - stable 1.101.0, the dated
eBPF nightly, bpf-linker 0.11.1 through the repository's own
bootstrap (the sandbox needed one user-space addition: the
`zstandard` module, the extractor the bootstrap script looks for) -
so every suite below ran on this machine.

**The trailer probe, in a throwaway clone, read as raw bytes.** The
sandbox itself carries no built-in or overriding git hook: no
`core.hooksPath`, only the inactive `.sample` templates, no `git`
wrapper, no CLI configuration that names a trailer. The vendor line
the owner saw was never a hook's work - it is an instruction the
harness hands the agent, and an instruction is refused by not
writing it. The repository's own gate is the belt over that: once
`core.hooksPath=.githooks` is armed (the wiring `gate-keepers.sh`
section 0 installs), a commit carrying a planted
`Co-Authored-By: Z CLI <noreply@z.ai>` was REFUSED by the commit-msg
gate with HEAD unchanged (`1364b48` before and after, the offending
line named in the refusal), and the owner's shape - one owner
`Signed-off-by`, one owner co-author trailer, no other - landed
byte-for-byte (`git cat-file -p HEAD` read back: zero vendor lines,
the two trailers exactly). With the hooks DISARMED the same vendor
line lands unchecked, which is the proof the gate is the thing
standing guard and not a decoration; with the hooks disarmed the
sandbox still added nothing to the owner's shape. The gate's own
fixture matrix passed ten of ten. The hooks were then armed on the
working clone before the first commit, and every commit of the night
went through a helper that reads the formed commit's trailers back
before it pushes.

## 1. The theme row's laser pair is named `laser` (`c09fe80`)

The owner's rename: `laser-nanoseconds` is `laser` from now on. The
pair's bytes are untouched (`#ff0048` into `#2d1118`, the measured
He-Ne line); the enum variant, the file spelling, the refusal's fix
text, the theme row's cell word, the example config, the README, the
rules inventory and the measurement script all carry the new name.
A renamed theme keeps the rebrand's own migration law: a sealed
config that still spells `laser-nanoseconds` boots on the LASER pair
it always named - never silently on the default purple - and the
save side writes the new word. Pinned by
`the_laser_pair_is_named_laser_and_its_old_spelling_still_loads`
(the spelling round-trip, the old spelling's landing, the fix naming
the new word alone); the one pin that once proved `laser` was an
unknown word now proves the refusal on a word no spelling ever
named. Settings pins: 33 of 33.

## 2. The oQs-control's content follows the owner's sketch (`694c407`)

The sketch, read as the target and improved only where the owner
asked for professional wording:

- **The gap lines.** A rule separates groups and nothing else. The
  rule between `save-setup` and `setup-float-position` and the six
  that stood between every two look rows (button-style, size, fade,
  engine, theme, motion, opening) are gone - too many bars cut the
  blackhole backdrop the owner watches. Eight seams stay, each
  pinned by the labels it stands between (under MAIN, under the
  save rows, above the session estate, above and under ADVANCED,
  above and under MASTER, and the footer's own).
- **The canvas row is an indicator alone.** The label reads
  `autodetect-canvas-screen: WxH` (the owner's word order), the
  live output as the compositor reports it; the preset pills, their
  active flag and their `SetCanvas` action are retired. The file's
  preset table stays the sealed file's own lane - the settings law
  still reads it, so an older config never bricks.
- **MASTER** replaces PROGRAM and carries the engine row, named
  `oQs-ZADC engine tune: <profile>`; the bubble-animation and the
  opening-cinematic rows moved into the look group.
- **The typed lanes** read add, del, save - `add-session
  del-session save-session`, `add-color del-color save-color` (the
  singular, the plural `-colors` retired) - each lane with the
  owner's second guide line: add-bubble when no key row exists,
  add-session first to type, the color format and its verdict. The
  guides are worded to fit the body size tier: a longer line steps
  a tier down under the adaptive fit, and a pin now holds every
  guide at the body tier.
- **The color label** reads `color: #rrggbb` alone (the "default,
  never removed" suffix retired; the dimmed `del-color` carries that
  floor), and the parting guide `// click close when you need a
  rest` stands under the engine row.
- **The footer's gap line.** The owner's sketch draws a gap between
  the verbs and the version rows; it rides as the smooth rule bar
  every group wears. The BARE DASH glyph night-cybergym-10
  predecessor retired stays retired - no `-` label exists.

Two things in the sketch were read as the owner's notes, not rows:
the words `focus` and `end` after the version row. One name was
kept against the sketch's spelling: `rounded-square` (the sketch's
`round-square`), the established adjective and the pinned word.
Both are one line away if the owner reads them otherwise.

**What proves it.** The shipped view's whole label sequence is
pinned line for line against the sketch
(`the_windows_labels_follow_the_owners_sketch`: 41 labels - titles,
guides, values, gap lines), the verbs' order and row by
`the_lane_verbs_stand_in_the_owners_order`, the eight seams by the
rewritten rule pin, the canvas row by
`the_canvas_row_is_an_indicator_alone`. The scroll-ceiling pins
measure the deepest content row over cells AND labels now (the
parting guide is a label under the last cell row). The proof
battery's two fixed click pixels moved with the layout - the float
door rose one rule slot to (500, 313) on the 1280x720 seat, the save
row holds (440, 282) - `pr_edit.py` and the unit pin that locks
them together rewritten in one move. The unit suite: 532 passed, 10
ignored (the measured and preview lanes), 0 failed;
`build.sh check-all -q` green inside its two-minute law (fmt, clippy
`-D warnings`, the suite); `gate-keepers.sh` green through all
sixteen sections. The window was rendered whole at three scroll
depths (`oqs_control_window_preview`, a local preview lane) and read
by eye: the save rows one group, the two guide rows one size, the
look group unbarred, MASTER with its indicator and tune, the footer
with its gap line.

## 3. The precision question - the owner's PUBG shape

**What is proven on zenictra's own wire.** Scope held, fire pressed,
fire released, scope released is the two-key interleaving pin
(`two_held_keys_are_two_independent_fingers_through_any_interleaving`,
run this night: pass): the scope's down frame (slot, fresh tracking
id, position, `BTN_TOUCH 1`), the fire's down frame on its own slot
with a fresh id and no button edge, the fire's lift leaving the
scope's finger on the wire, the scope's lift lowering the button -
in both lift orders, the two ids distinct. `r` beside a held `w` is
the same shape. The seven-key shape lifted in a shuffled order holds
fourteen frames, one slot each, the button rising once and falling
once. Nothing in the press or the lift path reads or writes another
slot's state; the kernel's multitouch core carries every slot the
device declares (50). This half is at its peak and was left alone.

**What the evidence says about the rest.** The mouse's sweep does
not ride zenictra's wire at all: it reaches Waydroid through the
compositor's pointer. Waydroid's own Wayland client (the hwcomposer
repository, `wayland-hwc.cpp`, lineage-20 and lineage-18.1) turns
the compositor's pointer and its touches into two different pipes -
`/dev/input/wl_pointer_events` (absolute axes, relative deltas, the
button) and `/dev/input/wl_touch_events` (a protocol-B touchscreen
whose slot table is `MAX_TOUCHPOINTS 10`) - two virtual devices
inside Android. zenictra's bubbles ride the touch pipe; a held mouse
drag rides the pointer pipe. Three live pointers across two devices
- the mouse, the scope, the fire - is a shape a phone never
produces, and the owner's own measured ceiling on Waydroid is about
two simultaneous touches (the 2026-12-20 beta run, the FAQ). Release
the scope first and the mouse and the fire are two: the fire
answers - the owner's observation, read by the numbers. The
bridge's own ceiling is ten, so the ~2 lives in Android's or the
game's reading of two devices, never in the kernel and never on this
wire. The forwarding of touches to Waydroid is the compositor's
feature, not a given (a compositor that forwards only the pointer
is a documented upstream case:
https://github.com/linuxdeepin/treeland/issues/1842).

**What this night could not measure.** The sandbox carries no
`/dev/uinput` and a 5.10 kernel (below the tap's 6.6 floor): the
click battery that reads the virtual touchscreen's bytes back runs
on the CI fleet, not here, and no Android seat was available to
measure the game's or the reader's handling of two devices. The
record claims exactly what ran: the pins above, the source read, and
nothing more. The FAQ carries the one-minute test that names which
half drops a chord on the owner's own machine (the bubble's press
motion for the keyboard, `evtest` on the virtual touchscreen for
the wire).

## 4. Findings reported, not silently fixed

- **The first-run layout spaces for the STORED canvas.** `on` builds
  the default layout for `settings.canvas` (the sealed file's
  preset, 1920x1200 unless the file says otherwise), not for the
  live output the canvas row now reports. Unchanged by this night,
  and never re-spaced by the retired pills either (they moved a
  setting, not a layout); with the pills gone it is the one place
  the stored canvas still decides something. A first run on a
  larger panel would plant the default bubbles in the smaller
  space. The fix is small (space for the live output the overlay
  lane reads) and waits for the owner's word.
- **The Supermassive lane's deliver-slice row on the 7.0 AWS
  runner** read red once on `c09fe80`'s wave: a median of -10 us
  (the largest of nine records 9 us) against the pin 22 us, band
  -8..52, the seat-load witness calm. A theme's name cannot move
  the input path; the quantity sits at the noise floor two
  microseconds under the band's lower edge. The re-sample, allowed
  once by the estate's own law, read a median of 4 us (the largest
  of nine records 6 us) - inside the band. The pin of 22 us sits
  above where the runner reads on this day (single-digit records
  on two consecutive runs); a re-calibration from the logged
  population is the lane's own retune path and waits for the
  owner's word - a band is never widened by hand.
- **The Supermassive E2E leg on 6.8 noble** read the frame write
  cost red once on `694c407`'s wave: a median of 86 us (the largest
  of nine records 110 us) against the pin 44 us, band 9..79, the
  seat-load witness calm. The same binary's write row read 21 to
  49 us on the push's other full legs (7.4, 6.12 RT, 6.6, head) and
  the overlay's window content is not on the write path. The
  re-sample read 34 us - inside the band.
- **One lesson in operating the fleet:** every workflow runs one
  lane at a time per branch (`cancel-in-progress: true`); re-running
  an OLDER run while a newer one is in flight cancels the newer.
  The Supermassive run of `694c407` was cancelled that way by the
  re-sample of `c09fe80`'s and was re-run to green once the older
  had finished. The order that keeps every wave whole: let the
  running lane finish, re-run what is red, then push.

## 5. The fleet

Every push burns every lane (the unfiltered-CI law): fourteen
workflows a wave - CI, CodeQL, Cross-Arch Parity, Fuzz, Gate-keepers,
Kani, Miri, Proof, Reproducible Release Chain, Resource Contract,
Security Audit, Supermassive, Supermassive E2E, and the Lane
Janitor on its own schedule. Read from the GitHub API, by commit:

- **`c09fe80`** (the laser rename): thirteen lanes green on the
  first run; Supermassive read one red row - the deliver slice at
  the band's lower edge (section 4) - and green on its re-sample
  (160 probes, 0 skipped). Fourteen of fourteen.
- **`694c407`** (the window's content): thirteen lanes green on the
  first run, Proof among them (the proof battery's two fixed click
  pixels found their cells on the real seat after the float door
  rose one rule slot); Supermassive E2E read one red row on its 6.8
  leg - the frame write cost (section 4) - and green on its
  re-sample (174 probes, 0 skipped), its Supermassive run green
  after the re-run section 4 names. Fourteen of fourteen.
- **`68f3380`** (this record, the rules inventory, the FAQ, the
  README and the changelog): thirteen lanes green on the first run,
  no red row, no re-sample - the whole night's bytes read whole.
  (The closing commit that writes this line cannot record its own
  wave; its reading is the owner's to read on the fleet's page.)

Two red rows in two waves, both latency readings on tight bands
with a calm witness, both inside their bands on the one re-sample
the law allows, neither on a path the night touched - recorded
here by their numbers, not smoothed over. The proof battery's
moved pixel was read on a real seat by the Proof lane and by the
eight full legs of the E2E fleet; the KVM fleet, not this sandbox,
is where the touch wire's bytes were read back this night.
