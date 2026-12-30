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
  lane reads) and waits for the owner's word. (It landed in the
  continuation - section 6.)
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

## 6. The continuation (2026-12-30 into 12-31) - the owner's word a second time: the gap above MAIN made real, the owner's two lines kept, the adaptive canvas made real

The owner sent the night's ask again with the sketch whole. Nothing
was taken on the record's word: every claim above was re-read against
the tree and the fleet before anything moved. The session check ran
again on a recycled sandbox (the clone at `222fd2e`, the identity,
`commit.gpgsign` false, the credential helper, `ls-remote`), the
trailer probe ran again in a throwaway clone (A: armed + the vendor
trailer REFUSED, HEAD unchanged; B: armed + the owner's shape landed
with zero vendor lines; C: hooks off + the vendor trailer landed
unchecked - one line - so the gate is the thing standing guard; D:
hooks off + a bare message, nothing added; the fixture matrix 10 of
10), and the fleet read 13 of 13 green at `222fd2e`, attempt 1, none
in flight.

**The sketch against the window, line by line.** The rename, the
eight seams, the indicator row, MASTER, the typed lanes, the footer
and its version row all stood as section 2 says. Three things did not:

- **The gap above MAIN was still too small - the owner's own
  catch, and the eye confirmed it.** The window was rendered whole
  (`oqs_control_window_preview`) and read: MAIN stood the 3 px rule
  margin under the header's ceiling bar while ADVANCED and MASTER
  stood 19 px clear under their own rules. The content now opens with
  a LEAD (`SHEET_CONTENT_LEAD`: a rule slot's slack under its bar
  plus the row gap, 16 px on today's constants), so MAIN clears the
  header's bar by exactly the air a row keeps under any seam - 19 px,
  bar bottom to row top. Pinned by
  `the_first_content_row_clears_the_header_bar_like_any_seam`
  (MAIN's clearance measured equal to the seam's, and the lead equal
  to its own arithmetic); the proof battery's two click centers
  moved with the rows ((440, 298) and (500, 329) on the 1280x720
  seat, the unit pin and `pr_edit.py` in one move); rendered again
  and read by eye before the push (`b43680f`).
- **The parting guide named the fold, not the rest.** The sketch's
  line is the turn-off verb; the window read `click close`. It reads
  `// click turn-off-zenictra for a rest` now - the sketch's own
  clause ("when you need a rest") ran three glyphs past the 44 the
  body tier holds at the content width and would have stepped a size
  tier down, so the clause is shortened and the verb kept.
- **The color lane lacked its arm step.** The sketch's third guide
  (`click add-color first`) was missing; `// click add-color first to
  type` rides under the hex line now, the shared block's guide count
  reads one to three, the label pin follows (42 labels, every guide at
  the body tier), the seam pin names the new parting word, and the
  preview lane renders a fourth depth that lands on ADVANCED
  (`6a6b9da`).

**The adaptive canvas was a claim until this continuation.** The
owner's law says zenictra is adaptive and nothing about the screen
size is switched by hand - and the canvas pills were retired on that
word. Section 4 named the one place the law did not reach; read
whole, it was worse than a first-run wrinkle. The stored `canvas` had
exactly ONE functional reader in the tree - the first-run layout in
`on` - and on a first run that canvas is always the base 1920x1200
whatever the panel (the file that would carry another preset does not
exist yet). So the pad was spaced for 1920x1200 on every panel, and
on a smaller one its lower arrow row stood off screen - with no pill
left to correct it, and `config-setup-new` the second door to the
same staleness. The lane now lives after the scene's connect
(`player_persist`'s `space_pristine_pad`, `e7dbef0`): a still-PRISTINE
layout - bubble for bubble the default pad, what a first run or
`config-setup-new` plants - takes the canvas the compositor just
configured, the scene repaints on it (`Scene::replace_layout`), and
the sealed file is written once through the one writer. Three
verdicts, each by law: a bubble the owner moved never re-scales; the
base canvas rewrites nothing; a compositor that has named no valid
output (the canvas grammar's own verdict, `canvas_for_output`) leaves
the pad to the stored canvas - which is a fallback now and nothing
more. Pinned in `test/config_tests_3.rs`: the base identity, the
proportion, the reach (every bubble whole on screen on five canvases
from 640x480 to 3840x2160 at the largest button, 64 px), the
live-output verdict, and the pristine law ending at the owner's
first move.

**What proves it on a seat: the pristine battery** (`b144fb6`,
`76159ae` - `scripts/proof/pr_pristine.py`, run by `nightproof.py`
after the edit battery). It boots the player on an EMPTY config home
against the headless sway seat and reads all three halves back: the
sealed file's four arrows at the places the proportion law names for
the canvas THE PLAYER itself reported (never the battery's
assumption; a seat the base canvas fits exactly refuses to pass); the
screenshot's ink in the spaced pad's box and nothing at the base
canvas's place once the opening lands; and `off`, `on` again - the
file's bytes and its modification time standing. Its first live run
failed closed and named the cause in its own row: the player refused
to start, "cannot open the pinned control map (is the tap attached?)"
- the battery booted `on` without planting the tap; the edit battery
it follows plants it first, and it now does the same (`76159ae`). The
readings after the fix, x86_64 and arm64 alike: the live output
1280x720; the file reads `up (80, 336)`, `left (80, 432)`,
`down (153, 432)`, `right (153, 336)` - the proportion law's places,
not the base's; 5836 px of ink in the pad's box and 0 px at the base
canvas's place; the second boot leaves 1182 bytes and the
modification time standing; `PROOF-VERDICT: PASS (89 probes,
0 skipped)`. The unit pins ran in the sandbox (536 passed, 10
ignored); the seat's reading is the Proof lane's, both architectures.

**Read as the sketch's notes, not rows; kept one line away.** The
words `focus` and `end` after the version row. Four names the sketch
spells one way and the tree another, each a one-line change if the
owner reads them otherwise: `list-bubble-keys` (the sketch's
`list-bubbles-keys`, the night-cybergym-7 word); `rounded-square`
(the sketch's `round-square` - the grammar fix the owner delegated);
the theme row's lineage order (spaceship, z-cyber-blade, oQs, laser,
mariana, forest, carbon, aurora-borealis, codename-storm, the Tron
pair) against the sketch's listing (oQs first, codename-storm second);
and the keys grid's ten no-shift symbols (the sketch's backtick is
not a key in the 50-key domain - a domain change, never this
revision's).

**The fleet, by commit.** Every push burns every lane and each lane
runs one at a time per branch (`cancel-in-progress: true`), so four
commits inside ten minutes supersede their own waves; what each wave
read before the next push cancelled it is recorded as it read:
`b43680f` seven green, six cancelled; `6a6b9da` twelve green, Miri
in flight when the next push landed; `e7dbef0` thirteen cancelled
within the minute; `b144fb6` six green then the Proof lane red on
both architectures - the battery's own fail-closed row, section
above - with five lanes in flight when the fix pushed; `76159ae`
(the fix): thirteen of thirteen green on the FIRST run - CI, CodeQL,
Cross-Arch Parity (arm64), Fuzz, Gate-keepers, Proof, Reproducible
Release Chain, Resource Contract, Security Audit, Supermassive, Kani,
Miri and Supermassive E2E - no red row, no re-sample, the latency rows
quiet on a path this continuation never touched. (The docs commit
that writes this line cannot record its own wave; its reading is
the owner's to read on the fleet's page.) The lesson of section 4
stands: let the running lane finish before any re-run, and the latest
push's wave is the one that reads whole.

## 7. The question, answered

The answer stands as section 3 read it, the FAQ's one-minute test
beside it, and the owner's two chords read separately:

- **It is none of the four as a FAULT.** Not the Linux kernel: the
  multitouch core carries every slot the device declares and the
  click battery reads each frame back byte for byte. Not the PC. Not
  zenictra's wire: scope held, fire pressed, fire released, scope
  released is the two-key interleaving pin (and the same pin covers
  `r` beside a held `w`) - two independent fingers through any order
  of arrival, nothing in the press or the lift path reading another
  slot. What the sandbox could not measure is named in section 3: no
  Android seat, no game - the record claims the pins, the source
  read, and nothing more.
- **Scope held, aim swept, fire pressed: the SHAPE is one a phone
  never makes.** On Waydroid the mouse's sweep rides the compositor's
  POINTER pipe and the bubbles ride the TOUCH pipe - two virtual
  devices inside Android (Waydroid's own client, read from its
  source). Three live pointers across two devices (the mouse, the
  scope, the fire) stand over the platform's measured ceiling of
  about two, and the collision lives in Android's or the game's
  reading of two devices at once. Release the scope first and the
  mouse and the fire are two: the fire answers - the owner's own
  observation, read by the numbers. A build that routes the aim
  through the SAME touchscreen as the bubbles would hand the game
  one device, the phone's shape; the tap observes letters only by
  the privacy law, so that is a design decision for the owner, not a
  bug fix, and nothing here claims it was built.
- **Reload beside run: one device, two touches, and still
  "sometimes".** With no mouse in the chord two touches ride ONE
  device - at the measured ceiling of about two, and a chord that
  fails sometimes yet answers when one key is pressed first is also
  the keyboard's own signature: a board that never reports the
  second keydown of a near-simultaneous pair sends nothing for the
  tap to hear (the FAQ's third candidate).
- **One minute names which half drops** (the FAQ): press the chord
  and watch the bubbles - a bubble whose press motion never plays
  never reached the kernel (`sudo libinput debug-events` while
  holding the keys names the board); bubbles that play while the
  game stays silent have reached the wire (`sudo evtest` on
  `zenictra-virtual-touchscreen` shows every frame), and the drop
  is downstream of zenictra.

## 8. The small ask, third of the night: the window stands open from the boot

The owner's word, small and exact: when `zenictra on` runs, the
oQs-control window is already standing, open at once - until now
it always started folded away, one console click from view.

**The law.** One named const carries it: `MenuState::BOOT` (the
Window state), read by the scene's constructor in place of the
old Closed literal, so the unit pin and the constructor read one
law. The world's first frame after the opening cinematic carries
the panel at its parked-or-centered place; the console's single
click now FOLDS it (the door toggles - the click that opened it
before this night), a second click stands it open again, and a
mode flip's settle folds it as it always did. The unit pin
`the_window_stands_open_at_boot` holds the const's value, so the
constructor's word cannot drift back to Closed without a named row
reading red.

**The honest cost, measured before the fleet ran.** A standing
window is a LIVING window by design (night-cybermaster-4's
see-saw, the rim's walking crest, night-cafe-1's 32 ms tick): every
tick is a full-canvas clear, render and commit. Benched in RELEASE
on this sandbox at the proof seat's 1280x720: an open-window frame
costs ~1737 us against a closed frame's ~171 us - the window's own
paint is the whole cost - so a standing window spends ~5.4% of one
core while it lives, against ~0.1% folded. The owner already pays
this whenever the window is open today; the change makes it the
DEFAULT state, and the record states the number rather than hiding
it.

**What that means for the instruments.** Three measurement lanes
measure the quiet player their rows pin, and a standing window is
not quiet:
- The idle contract (resource-contract.yml): "the landed player is
  the quiet player by construction" was the row's own premise -
  5.4% against its 1.0% ceiling is a deterministic red. The window
  now folds on the console's own click before the sampler opens,
  the fold named in the ledger: the contract keeps its ceiling's
  meaning, the ENGINE alone, idle.
- The render metrics (sm_bubble): the sample region's right side
  crosses the standing panel's left border, a border that repaints
  at the rim's pace - the window folds before the baseline, the
  region reading the bubbles alone as its bands were calibrated.
- The idle witness (supermassive-test): the zero-timer law's
  parked player folds the same way before its 10 s window.
The seat-load witness (steal, runqueue wait) measures host
contention, never the guest's own CPU - a standing window does not
elevate it; the latency slices are key-anchored and the frame-write
row samples the uinput write lane - none of them reads the
ambient.

**What proves it on the seats.** The Proof lane's own batteries
gained two rows each, before any of their old flows: "the window
stands open at boot" (the panel's own slice - its interior, clear
of every bubble - read against the sway-empty warm frame, painted)
and "the console click folds the standing window" (the ink left
the slice, the residue quiet against the warm frame). After the
fold each battery's whole existing flow runs on the folded desktop
its pixels were calibrated against, byte for byte the rows that
already passed. The measurement folds are named in their own
ledgers, never silent.

The wording follows: the source's own doc, the README's console
and window paragraphs and its `on` paragraph, the glossary's
console entry, the FAQ's window passage, RULES' new law row, the
credibility ledger's row 74, the changelog and this record.

**The fleet's own reading (the commit that carries the law,
`fb5cc78`): thirteen of thirteen green on the FIRST run, no red
row, no re-sample.** The Proof lane's new rows read on both
architectures alike: "the window stands open at boot" - 57600 px
of the panel's interior painted before any click, the whole slice
- and "the console click folds the standing window" - 57600 px
left, 0 px of residue - twice (pr_window's seat and pr_edit's),
`PROOF-VERDICT: PASS (93 probes, 0 skipped)`. The idle contract's
own ledger carries the fold note and then reads idle CPU 0.00%
against its 1.0% ceiling; the supermassive idle witness reads
0.00% over its 10 s window the same way; the render metrics read
on the folded desktop; the latency legs (Supermassive E2E) held
every band with the window folded nowhere near their key-anchored
slices - the seats that boot the player with the window standing
are the ones whose rows measure it, and every one of them green.
(The closing commit that writes this line cannot record its own
wave; its reading is the owner's to read on the fleet's page.)
