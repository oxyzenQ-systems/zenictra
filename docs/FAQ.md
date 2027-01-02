<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# zenictra FAQ — desktop, guest, and CI usage

The usage question bank. Every answer names the mechanism that
verifies it — the same claims discipline the rest of the tree
carries. The source code is the single source of truth; when a row
below disagrees with the binary's behavior, trust the binary and
open an issue.

## Desktop (the everyday lane)

### What is the daily usage on a desktop?

Attach once per boot, then play as your own user:

```bash
sudo zenictra attach    # once per boot — the tap plants and hands over
zenictra status         # read-only report
zenictra on             # the bubble lives; the terminal stays silent (clean lane)
zenictra on -v          # the depth lane: every build/kernel/Wayland fact,
                        # the live setting ledger, and the per-key letters
zenictra off            # the gate closes (idempotent)
sudo zenictra detach    # once, when you are done for the session
```

Verified by: the proof battery's lifecycle probes
(.github/workflows/proof.yml), on every push, on the runner kernel.

### Which kernels run zenictra?

Linux 6.6 LTS or newer — the night-independent-3 law. 6.5 and older
refuse at attach with the release named (see
[KERNEL_COMPATIBILITY.md](KERNEL_COMPATIBILITY.md)). Verified by:
the unit-pinned `kernel_floor_verdict`, and the supermassive-e2e
lane's live legs — 5.15, 6.1, 5.4 witnesses refusing, 6.6/6.8/head
witnesses running the full battery inside KVM micro-VMs, and —
since night-frontier-Z10 row B — the pinned 6.12 PREEMPT_RT
witness (its own kernel line by the RT-aware keying) carrying
the full battery.

### Which compositors show the bubble?

Anything speaking `zwlr_layer_shell_v1` v4 — KDE's KWin (the owner's
seat) and sway (the proof seat) are the verified pair; the protocol
is the shared contract. There is no X11 lane, by contract and by law
(QA.md Q3). Verified by: the proof battery's headless sway seat and
the static battery's no-X11-soname probe.

### Does zenictra see my passwords?

It observes key PRESSES AND RELEASES over the 50-key domain —
a..z, 0..9, the ten no-shift symbols `-=[]\;',./` and the four
arrows, widened to exactly that at night-cybergym-3 — through a
kernel-side filter; F1 left the domain when the edit mode moved to
the terminal lane (night-masterclass-5: the key goes back to the
apps that own it, a browser's help first). The filter drops
everything else (space, enter, tab, backspace, the modifiers and
every shifted `!` / `?` spelling, autorepeat, the F-keys) before
the ring buffer is ever woken. Be exact about what that means: a
password typed in lower-case letters and digits is inside the
domain, so its key codes pass the filter like any bubble key.
What zenictra does not have is a place to keep them — no keystroke
buffer, no stats map, no log; an event is matched against the
bubbles and dropped, the release half exists so a hold bubble
knows when to lift the virtual button, and the modifier state is
never observed (upper and lower case are one code). The only
persistent runtime state is the config file
(`~/.config/zenictra/zenictra.toml`): pixel coordinates, colors,
and modes — never key text. Verified by: the filter unit tests, the
Kani filter-laws family (the domain proven over all 2^32 keycodes),
and the zero-storage-shape audit records.

### Which keys can a bubble take — and why no `ctrl+1`?

A bubble key is one of exactly 50: `a`-`z`, `0`-`9`, the ten
no-shift symbols `-=[]\;',./` and the four arrow keys. That is the
owner's deliberate simplicity law (night-cybergym-3 widened the
domain to exactly this and no further): zenictra is not an
emulator's gamepad, so there are no chords — no `ctrl+1`, no
`ctrl+shift+c`, no `alt`-something. The wire carries a key code
and a press/release value, never a modifier state; a bound key
therefore still fires while you hold ctrl or shift. Outside the
domain, refused by the kernel filter itself: F1–F12, space,
enter, tab, backspace, the modifiers, caps and every shifted
spelling (`!`, `?`, an upper-case `A`) — and the key positions
are the US layout's. Space is a special honesty case: the owner's
list names it, the code does not take it (KEY_SPACE 57 is outside
all three filter rows), and this answer keeps the two apart. Audit
it yourself, no root needed:

```bash
python3 scripts/proof/audit_keys.py
python3 scripts/proof/audit_keys.py --config ~/.config/zenictra/zenictra.toml
```

The first prints the 50-row table (each key against the kernel
filter, the kernel's own input-event-codes header and the glyph
face) and the refusal list; the second checks every `key = "…"`
bind in a config for domain, double binds and glyph, and names
keys that common apps own as shortcuts. Either exits 1 with the
findings named; gate-keepers step 2 runs the table on every push.

### Will zenictra run my Waydroid or Steam game smoothly?

It does not promise that — no 99%-smooth claim is made, by the
owner's own word. A Waydroid container, a Steam game through its
runtime or any other target has to be set up from that target's
OWN settings — Waydroid's, Steam's — to run at its best, and none
of that setup lives in zenictra. What zenictra owns is the wire: a
key press becomes a real multitouch at the bubble's center (the
click battery reads the bytes back on every push). The target
turning that touch into a game action is the target's behavior —
recorded as the owner's dated run, not as a re-runnable
instrument ([docs/CREDIBILITY.md](CREDIBILITY.md)).

### Why did a bubble key do something else in my browser?

The tap is passive: the letter is never consumed, so a bubble
bound to a key the focused app also uses fires both — zenictra's
click and the app's own shortcut. The owner's case: watching
YouTube, a bubble bound to `f` for "next video"; the browser's
`f` shortcut answered as well, and the rebind to `v` — free in
the browser — clicked next. Before a session, check the target's
keys and rebind a colliding bubble; the keys audit names the
common shortcut keys against your config
(`scripts/proof/audit_keys.py --config …`).

### Why did the player's lines zig-zag in my terminal?

Before night-cybercryo-1 the letter-line close lived on the
session, and a banner written from a path that never called it
glued onto the typed letters or started mid-column. Now every
line the player writes — notice, error, battery marker — goes
through ONE writer that closes the open letter line first:
lines start at column 0 in a small or a large terminal, and the
edit help is compact.

### Where do the touches come from?

From one virtual touchscreen zenictra creates in the kernel
(`/dev/uinput`, named `zenictra-virtual-touchscreen`): a Linux
multitouch device (MT protocol B) where every bubble owns ONE touch
slot — a key press becomes a touch-down at the bubble's center
(slot, fresh tracking id, position, BTN_TOUCH), the keyup becomes
the lift, and N bubbles are N simultaneous independent touches
(oQs-ZADC). The wire carries all N slots at once; a consumer
below the compositor may cap simultaneous touch points below N
(measured on Waydroid: ~2, the owner's beta run of 2026-12-20) —
test the target's input path before relying on more than 2
simultaneous bubbles. The SHAPE of that cap, read from Waydroid's
own source (night-cybermaster-5): Waydroid's Wayland client turns
the compositor's pointer and its touches into TWO different virtual
devices inside Android — the pointer pipe (`wl_pointer_events`:
absolute axes, relative deltas, the button) and the touch pipe
(`wl_touch_events`: a protocol-B touchscreen carrying up to ten
contacts, `MAX_TOUCHPOINTS 10`). zenictra's bubbles ride the touch
pipe; a held mouse drag — the aim sweep — rides the pointer pipe;
so a game holding both sees pointers arriving from two devices, and
how a game marries two devices is the game's own law. The bridge's
own ceiling is ten, so the ~2 above lives in Android's or the
game's reading, never in the kernel and never on this wire. NO motion ever rides the wire — a touch lands
where it lives, so the game below can never read a bubble press as
a swipe. Beside it rides the virtual pointer
(`zenictra-virtual-pointer`, absolute axes plus BTN_LEFT — the
ydotool shape) for the ring pass-through replays and the arrow
keys; the two devices share one grant. Writing
`/dev/uinput` needs root — the ONE permission `on` rides is the
grant `sudo zenictra attach` arms for your user (one ACL entry on
the node, read back and proven by a real open AS that user before
the verb returns; no udev rule, no systemd unit, no re-login —
night-latenight-1; the injector's own refusal names the command).
Verified by: the
click battery, which reads the touchscreen's evdev node back
(the tap, hold, and multitouch laws, byte for byte).

### Why does fire not answer while I hold scope and sweep the aim?

The owner's shape (night-cybermaster-5, PUBG on Waydroid): `e`
held for the scope, the mouse sweeping the aim, `f` pressed to
fire — "sometimes it fires, sometimes not; release `e` first and
`f` answers". The halves, by what is proven:

- **zenictra's wire is not where it lives.** Scope held, fire
  pressed, fire released, scope released is exactly the two-key
  pin (`two_held_keys_are_two_independent_fingers_through_any_interleaving`):
  the scope's down frame, the fire's down frame on its own slot with
  a fresh tracking id and no button edge, the fire's lift leaving
  the scope's finger on the wire, the scope's lift lowering the
  button — whichever order the keys arrive and leave in. The same
  pin covers `r` beside a held `w`. Nothing on that path reads
  another slot's state, and the kernel's multitouch core carries
  every slot the device declares (50).
- **The aim sweep rides another device.** The mouse's drag reaches
  Waydroid through the POINTER pipe, the bubbles through the TOUCH
  pipe (the previous answer): inside Android they are two input
  devices. Three live pointers across two devices — the mouse, the
  scope, the fire — is the shape a phone never produces, and the
  platform's measured ceiling on Waydroid is about two (above).
  Releasing the scope first leaves the mouse and the fire: two, and
  the fire answers — the owner's own observation, read by the
  numbers.
- **The keyboard is the third candidate.** A board that never
  reports the third key of a chord sends no keydown for the tap to
  hear.

One minute names which: press the chord and watch the bubbles —
a bubble whose press motion does not play never reached the kernel
(the keyboard: `sudo libinput debug-events` while holding the
keys); bubbles that play while the game stays silent have reached
the wire, and the drop is downstream of zenictra (`sudo evtest` on
`zenictra-virtual-touchscreen` while the chord is held shows every
frame). A build that routes the aim sweep through the SAME
touchscreen as the bubbles would hand the game one device, the
phone's own shape — it is a design decision for the owner, not a
bug fix, and nothing here claims it was built.

### Why do I top out at five concurrent touches or keys?

The owner's measurement (night-cybergym-12): five held keys, then a
sixth press does nothing; release one, and the next press works —
the total never passes five. The diagnosis, by elimination: it is
NOT zenictra's wire — the virtual touchscreen declares the law's
ceiling (50 slots, the band `on -v` names), the kernel's MT core
carries whatever a device declares, and Wayland's `wl_touch` has no
slot ceiling of its own. The cap is upstream and has exactly two
(or three) candidates: the PANEL (a 5-point digitizer is the
commonest touch hardware — `ABS_MT_SLOT` max 4, five physical
fingers), the CONSUMER under the overlay (an app may handle five
concurrent contacts and ignore the sixth), or — when the sixth
press is a KEYBOARD key — the keyboard's own rollover (many boards
register five concurrent keys and drop the sixth). One command
names which: `sudo evtest /dev/input/eventX` on the panel (the
ABS_MT_SLOT maximum), `sudo libinput debug-events` while holding
five keys and pressing a sixth (a missing event is the keyboard).
The full walk-through, with the 50-slot law's own history, is in
[WAYLAND_LEVERS.md](WAYLAND_LEVERS.md) — the estate leaves the
ceiling alone (five is the owner's own satisfied number) and
documents it, exactly as asked.

### Why does KRunner appear when I press a bubble key?

The click and the key are two halves, and only one of them is
zenictra's to isolate:

- The TOUCH half is precise and isolated by construction: it goes
  to ONE exact pixel (the bubble's center), the overlay itself is
  click-through (an empty input region — the bubble never steals
  its own touch), and the click battery proves the exact
  ABS_MT_SLOT + tracking-id + position + BTN_TOUCH bytes on the
  virtual touchscreen's own evdev
  node. Whatever window is topmost at that pixel receives it —
  that is correct touchscreen semantics.
- The KEY half is not consumed, and by law it never will be: the
  tap is PASSIVE (no device grab, no key blocking — the RULES.md
  posture that makes "it never records text" provable). The letter
  still reaches whatever holds keyboard focus.

On KDE Plasma those halves interact: when NO window holds keyboard
focus — for example right after a bubble's click closed the last
focused window — Plasma routes typed letters into KRunner's
desktop search, which pops its floating window over the top of the
screen. That behavior is upstream's own, documented in KDE bug
318538 ("Krunner grabs all key presses when no application has
focus", https://bugs.kde.org/show_bug.cgi?id=318538). If the
bubble's pixel then sits under KRunner's window, the click lands
on KRunner instead of the intended button — a z-order change
beneath the click, not an aiming error. That is the reported
"collision with krunner".

The desktop-side levers (zenictra cannot reach them, honestly):

- System Settings -> Search -> Plasma Search -> uncheck "Enable
  KRunner" (KRunner's own wrench button, left of its search box,
  opens the same page): typing on the desktop then does nothing.
- Upstream's own state: as of KRunner 6.30 the type-on-desktop
  behavior itself cannot be fully disabled while KRunner stays
  enabled — the KDE brainstorm threads record it
  (https://discuss.kde.org/t/disable-typing-on-desktop/50091 and
  https://discuss.kde.org/t/please-bring-back-type-ahead-search-option-for-the-desktop/44849).
- Do NOT remove the krunner package to "fix" this: it is part of
  the plasma-workspace session, and removing it on Arch breaks the
  graphical login (the owner's own crash-and-reinstall round trip).
- The practical habit: fire bubbles at a FOCUSED window's buttons
  (the letter then types harmlessly into that window, the click
  lands on it); after a click closes the window, focus falls to the
  desktop — press the next bubble key only after focusing the next
  target, or dismiss KRunner first (Esc).

Verified by: the click battery (the touch half's exactness) and
the filter's zero-blocking shape (the key half's passivity — the
tap's own lane); the Plasma behavior is cited upstream, not
reproducible in this repo's CI.

### Why did my chess knight stay put? (the click-click vs the drag)

The owner's chess.com report, honestly split into its parts:

- The CLICK itself was precise — chess.com's own selection highlight
  answered, so the press landed on the knight. What click-click
  demands is TWO pixel-exact presses: the piece's square AND the
  target square. A board square is roughly 75 px; a bubble placed
  by eye can have its center a few pixels off the intended square,
  and a press one square off is not a slower move — it is a wrong
  move (or a deselect). The center-pixel law is the fix on the
  owner's side: in the edit mode, center the bubble's circle ON the
  square it must click.
- The WIRE shape was the deeper problem — until oQs-ZADC retired
  the whole lane it lived on: before
  night-masterclass-5, a hold-bubble keydown while another hold key
  was already down wrote BTN_LEFT 1 a SECOND time — a double-down
  no human input ever produces, and game engines are the pickiest
  readers of input shape. The drag law then made that keydown a PURE
  AIM (the pointer walked with the button held; the raw evdev shape
  was one down, motions, one up). SINCE oQs-ZADC (night-cyberblade-2) the
  question is gone at the root: every bubble owns its multitouch
  slot, so a hold key and a tap key are two touches on two slots —
  no shared button to double-press, no walk to a second bubble. The
  click battery's multitouch row proves the new wire: two
  simultaneous touches, exactly one BTN_TOUCH 1 and one 0 in the
  whole stroke.
- THE METHOD NOW (the oQs-ZADC answer): click-click is the native phone
  method — tap the piece bubble, tap the target bubble: two
  independent touches, the exact shape a touchscreen chess UI
  (chess.com, lichess in phone mode) reads every day. The DRAG
  method (hold the piece key, hold the target key — the pointer
  walk) retired with the one-pointer lane: a touch cannot be walked
  to another bubble's position, so two hold bubbles are now two
  held touches, not a drag. The center-pixel law below still owns
  the precision half.
- The abort was chess.com's own rule: a player who stops moving
  (testing click-click that never completed a move) looks exactly
  like an abandoned game. That is the game's honest verdict on a
  test session, not a zenictra behavior.
- THE REVERSE DRAG'S STUCK REPORT (night-masterzen-1, closed): the
  owner's first drag moved the knight, the drag BACK refused until
  the real mouse stirred — and the wire named the shape. A grab at
  the pointer's own position carries no motion of its own (the
  kernel drops a no-op axis write), so the second down arrived with
  no fresh pointermove since the drop: the exact shape a human hand
  never produces. The grab-jitter law still precedes every AIMED
  press on the POINTER lane with a one-pixel jitter and back — two
  kernel-forwarded motion frames ahead of the down, the settle a
  human hand always makes. Since night-cybergym-18 a replayed CLICK
  is not aimed: the pointer still stands where the gesture pressed,
  so the button goes down in place with no motion on the wire (the
  jitter on a click was a tug on the cursor the owner could feel). A
  replayed drag keeps the aimed press, exactly the shape this report
  validated. The bubble half of the problem is
  retired with oQs-ZADC: a touch-down with no motion is the NATURAL
  touchscreen shape (a phone finger lands where it taps), so the
  touch lane never jitters and never needs to.

Verified by: the multitouch row's retirement (the historical
  one-button/drag row — the whole-stroke shape — is retired with
  the law it pinned; the grab-jitter row stays alive in the
  pointer lane's aimed replay press, which the battery no longer
  drives; the click's in-place press is pinned by
  `schedule_a_click_carries_no_motion`).

### How do I edit bubbles without opening a terminal?

The oQs-control — the console parked in the top-right corner until
you move it. It is CHROME, not a config bubble (no key, no binding,
never collides with the bubble list), and its face is the engraved
`oQs`. A single click opens the settings window; inside it,
`setup-float-position` is the edit mode's door (drag only — the
keyboard stays silent, so a game key pressed mid-drag can never
rebind a bubble), and `save-setup` settles the mode and returns to
play, writing the layout and the settings at once. A row that does
not apply to the current state renders dimmed, and an unmoved
press on the panel's body is swallowed — the only-button law: the
window resolves on its own verbs alone, never on a stray click.

The window STANDS OPEN from `zenictra on` itself
(night-cybermaster-5, the owner's ask: the controls are there, no
console click needed) — the world's first frame after the opening
cinematic carries it at its parked-or-centered place. The window
is INDEPENDENT (night-cybercryo-2, the oQs-ZADC
law): while it stands open, the input region claims only its own
panel beside the bubbles and the console — never the whole
output. The cursor outside it scrolls, clicks and types in any
app as if zenictra were not there; the window stays where it is
and never closes on its own; the cursor inside moves it (the grip -
the whole header block, the title included, since
night-cybermaster-4), scrolls it (a body drag) and presses its
cells. Only a window dragged by its grip, scrolled or resized owns
the whole output,
for as long as the button is held. It closes by `close`, by a
click on the console (the door toggles — a second click stands it
open again), `turn-off-zenictra`, `save-setup` or
`setup-float-position`. The console is MOVABLE: in the edit mode,
press it and walk with the button held — it parks wherever the
release lands, the place persists in the config (`console_x` /
`console_y`), and the window opens wherever the console stands.
A press that never leaves a few pixels is a click — the window
opens instead. The window itself moves by its header grip - the
whole header block, the strip, the title and the gap line
(night-cybermaster-4) - and parks the same way
(`window_x` / `window_y`); its height is
resized by the bar in the bottom edge, 300..=900, and never
persisted - a drag held past 200 ms freezes the window as a move
does and covers it (the panel's own black alone until 200 ms after
the release; night-cybermaster-4's follow-up). Every row of the
window, top to bottom, is walked once,
in the root README's oQs-control passage. The older ring lane still
works beside it:
three right-clicks on any bubble's ring (within 1.5 s) toggle the
mode — the rings are the only bubble-owned interactive pixels in
play mode, the centers and everything else stay click-through, and
a left click that does land on a ring is replayed on the virtual
pointer so the app below still receives it. There is no terminal
lane: the terminal verb retired with its bell (night-masterzen-1),
the overlay's own lanes are the mode's only entries. Verified by:
the edit battery's console rows in `scripts/proof/pr_edit.py` (the
click paints the panel, the console drag parks and persists) and
the window row in `scripts/proof/pr_window.py` (the header-grip
drag parks the window and the park persists in the file; since
night-cybermaster-4 the row drags by the title as well and reads
the second park back), beside
the gesture rows.

### What protects the config file itself?

The path-security law, night-masterzen-4, written after the
owner's cosmostrix reference. The config lives in exactly one
place: `~/.config/zenictra/zenictra.toml` (an ABSOLUTE
`XDG_CONFIG_HOME` may redirect the root — a relative value is
refused, it would move the file and every drag-save's writes
wherever the CWD points). The read is size-capped at 1 MiB (a
planted oversized file never OOMs the loader — the read is
take()-bounded, no stat-then-read TOCTOU), the file must be owned
by the running user, and it may not be group- or world-writable:
a config someone else owns or everyone may write is a planted
config, refused by name. The save is ATOMIC: a temp file created
with O_EXCL (a symlink planted at the predictable temp name is
never written through), fsynced, and renamed into place — a crash
mid-save never leaves a torn file, and a reader sees either the
old config or the new one. One accepted residual, the same stance
the reference project documents: a symlink planted INSIDE your
own config directory is not chased — planting it already required
write access to your directory, at which point your shell's own
rc files are the stronger target.

### Why did the option menu show two empty pills?

History first: the two-pill option menu this question answers
retired at night-cybergym-3, when the settings window replaced
it; the frame law it pinned is the one every window cell rides
today. The bug was a coordinate-frame error (night-masterzen-3),
found by the
owner's eye and pinned by an ink test at the owner's own canvas.
The pills' word box was computed in the CANVAS frame (the pill's
screen origin plus the word's offset) but compared against the
PILL's own frame pixels — the comparison could never be true at
any canvas size, so "edit" and "save" never painted, on any
machine, and the battery never caught it because it counted BOX
pixels (any pill-shaped diff passed). The law since: the word box
lives in the pill's own frame, exactly the way a bubble's letter
box does — and the unit suite now counts the WORDS' ink pixels
inside each pill, at 1920x1200. The "set" face never had the bug
(its frames matched); it was only ever the pills.

### The tornado came back once more — where does it live NOW?

Night-masterzen-4 hunted the last known family. Two real lanes
were found and closed. First, the tap could DROP events silently:
when the ring buffer filled (the player stalled longer than the
ring's keystroke backlog), a failed reservation threw the event
away — and a lost RELEASE leaked the held button on the virtual
pointer forever. The desktop dragged until a real click reset it,
which is exactly the reported shape. The tap still drops (it must
never block the input path) but it COUNTS the drops in a ledger
map now; the player polls the ledger and, the moment it grows,
lifts every touch and every held arrow in one honest resync (the
lift-all frame drops every slot in one report) — a
visible hiccup, never a stuck desktop. The ring also grew from
16 KiB to 64 KiB (~4000 keystrokes of headroom). Second, the exit
lane: the player exiting mid-hold (Ctrl+C with a key down, `off`
in the middle of a hold) used to let the virtual devices'
teardown speak for itself — the exit is now a full release of
everything held, on every exit path. If the cursor ever sticks
again after this build, the shape is new: note what you held, what
the game did, and whether the banner printed "the tap overflowed".

### Why did my knight stick on its second move until I clicked the
piece with the real mouse?

That was the one-button law's blind side
(night-masterzen-3), closed then and retired whole by oQs-ZADC.
The virtual pointer carried ONE button, and
the law already made a HOLD keydown while the button was down a
pure aim — but a TAP bubble's keydown still interleaved its full
click, so the wire carried BTN 1 ... BTN 1 BTN 0 while the drag
held the button: the double-down a human never produces and an
engine chokes on. The chess flow bit it exactly: hold `a` on the
piece (down at a), tap `c` at the target (the second down) — the
game's button state desynced and the knight stuck at `a` until a
real click on the piece reset it. The law since was: EVERY bubble
keydown while the button was down was a pure aim. SINCE oQs-ZADC
(night-cyberblade-2) the shape cannot exist: the hold key and the
tap key are two touches on two slots — the tap's touch rides beside
the held one, no button to double-press, no walk to the target
bubble. Verified by: the click battery's multitouch row (two
simultaneous touches, exactly one BTN_TOUCH 1 and one 0 across
the whole stroke).

### Why did my cursor shake until I forced `off`? (the retired
double-click)

That was night-masterzen-2's diagnosis and the lane's retirement
certificate. The old double-click flow attached the carried bubble
to a FREE cursor — the release without motion kept the carry, no
button held — and asked the compositor to keep delivering ungrabbed
motion to the surface. On the owner's KWin desktop that state was
the reported tornado: the cursor thrashed near the bubble, the
whole-output input region swallowed every click (moving the mouse
"did nothing"), and `zenictra off` was the only way out. The law
since: the release ALWAYS settles the carry — the carry exists
ONLY while the button is held, never past it. There is no
attach-without-hold, no hand-jitter floor, and no free-cursor
following anywhere in the code anymore; the held drag (press,
walk, release) is the one carry lane, the one the Wayland protocol
guarantees on every compositor. Verified by: the edit battery's
held-walk row (the drag parks the bubble at the release, button
held the whole way) and the retired law's absence from the wire.

### Why did a bubble click leave the cursor in the pointing finger and
kill every click? (night-cybergym-18)

The owner's report on `f4f57b0`: a click on a bubble's ring (never
the oQs-control window) and the cursor stayed a pointing finger, every
click on the desktop stopped answering while the bubble itself still
moved, and only a TTY could turn the player off. The night-cybergym-17
echo law was written for exactly this and never fired, for two
ordering faults. First, the empty input region was committed but the
request sat in the client's buffer — nothing flushed it before the
synthetic press — so the compositor still held the ring and handed
our own press back to the overlay. Second, the player read its
Wayland events only at the end of its loop pass, after the replay had
already closed the window, so the echo was always judged outside its
window. The echo armed a second replay, and the loop re-aimed the
cursor on the ring about every 60 ms: the magnetic pull, the stuck
finger, the dead desktop. The proof battery could not see it, because
its headless sway seat has no input backend for the virtual devices.

The law since is the replay schedule (`src/overlay/pass_through.rs`,
pinned against a modelled compositor): the empty region is applied,
and waited for with a sync roundtrip, before the synthetic press
exists; a click presses the button in place with no motion on the
wire; the ring region is applied again BEFORE the synthetic release,
so the release rides the app's own grab and the focus (with the
finger) comes home on the release itself. A press that still comes
home is recognized by the kernel's own timestamp and dropped, so it
can never arm a second replay. Two limits are compositor laws, not
bugs: while a bubble key is held, kwin freezes the pointer focus (a
held key is a touch point on the seat), so a click that lands on the
overlay during the hold waits for the key to lift and is dropped if
it lifts later than 200 ms; and a compositor that reads the press
after the region returned costs that one click — never the desktop.
If the cursor ever sticks again, note what was held, whether the
terminal printed "replay event(s) dropped" or "the echo law dropped",
and the compositor. Verified by: the thirteen pins in
`test/overlay/pass_through_tests.rs` (the schedule's shape, the
wrapping stamp window, and the modelled seat on which the old order
arms a second replay and the new order lands the click); the live
verdict on a kwin seat is the owner's to read, since this repo's CI
has no compositor that sees the virtual devices.

### Why is the cursor a pointing finger on the bubble's ring but the
app's own cursor in the bubble's middle?

Because the middle is not zenictra's pixel. A bubble key injects a
touch at the bubble's CENTER on the virtual touchscreen, and that
touch must reach the app below — if the overlay's input region
covered the center, every bubble key would land on zenictra's own
surface instead of the game. The center therefore stays a native
click-through hole in play mode, and Wayland gives a client no say
over the cursor outside its input region (there is no passive pointer
sight — see WAYLAND_LEVERS.md). The finger covers every pixel the
overlay owns: the bubble's outer ring band, the console, the open
window's own panel (since night-cybercryo-2 — an open window never
claims the whole output), and the whole output while a window is
dragged by its grip or a bubble is carried in the edit
mode (there the whole bubble is the finger). Two more shapes are
honest and expected: during a ring click's replay the app under the
pointer owns it for about 20 ms, so its own cursor may show for a
frame; and on kwin the cursor cannot change shape while a bubble key
is held, whatever the pointer moves over. The shape itself is named,
never drawn: zenictra asks for the theme's own `pointer` shape, so
the finger is whatever the desktop theme spells, and a compositor
without the cursor-shape extension keeps its default cursor.
Verified by: the input-region tests in `test/overlay/scene_tests.rs`
(the ring donuts plus the console's box in play mode, the whole
boxes in the edit mode) and the `cursor_shape_verdict` pin (the
enter's own serial is the only legal argument for the shape).

### Can bubbles move my game character?

Since night-masterzen-1: yes — an ARROW bubble injects the real
arrow key instead of a click. Set `inject = "up"` (or `"down"`,
`"left"`, `"right"`) on a hold bubble, press-and-hold its key, and
the character walks; two held arrows walk a diagonal. The fresh
pad is the a/b/c/d pointer row (night-cybermaster-7) and owns no
arrow: in the edit mode, press an arrow on the selected bubble and
it becomes that arrow's button (key and inject both), or write the
`inject` line by hand — then hold the bubble's key and the
character walks. Delete the `inject`
line to get the touch back. The four arrow keycodes ride the
POINTER device (the oQs-ZADC split: keys are the pointer's, touches are
the touchscreen's — the kernel-side
tap still observes LETTERS ONLY — the arrow lane is pure output,
the privacy story is untouched). Verified by: the click battery's
arrow rows (KEY_UP and KEY_RIGHT on the wire, held together and
lifted independently, no button, no axes).

### Does the first-run layout fit my screen?

Yes, since night-cybermaster-5. A missing config plants the
default pad (the a/b/c/d pointer row since night-cybermaster-7), and
the moment the compositor names the output
`on` spaces that pad for the output it named — proportionally,
every bubble on screen whatever the panel — and writes the file
once. The `canvas` line in the file is only the fallback for a
compositor that reports no output (a headless seat). Once you have
moved a bubble the layout is yours and never re-scales. Verified
by: `config_tests_3.rs` (the proportion, the reach on every canvas,
the pristine law) and the pristine battery on the Proof lane
(`scripts/proof/pr_pristine.py` through nightproof: the sealed file
read back on the seat, the screenshot, a second boot).

### Does zenictra have nanosecond precision?

No — and it never claimed it. The night-masterzen-1 audit grepped
every surface (README, FAQ, glossary, changelog, sources, scripts,
workflows, tests, fuzz) for a nanosecond claim and found exactly
one `nano` in the whole tree: a test-fixture directory name built
from `Duration::as_nanos()` — a uniqueness stamp, not a precision
claim. What the estate actually measures: per-key latency with a
nanosecond-resolution CLOCK read at millisecond honesty (the
reader thread's wakeup and the pipe add ms-scale noise), and the
click pacing on the kernel's own microsecond evdev stamps,
reported in whole milliseconds. A nanosecond-precision claim on
this pipeline would be a gimmick — which is why every doc and
every battery row speaks milliseconds, and the clock's resolution
is never presented as the measurement's accuracy.

Since night-master-infra-1 the WAIT side of the line is executable
proof, not prose: the inject lane's unit rows pin it on every CI
push. The clock row proves the monotonic read resolves below a
microsecond (4000 consecutive reads must show a strictly positive
sub-microsecond step — a microsecond-quantized source fails the
row by construction); the wait row proves `pause_ns` never lands
early on any branch; the battery row pins the median landing
inside the 200 µs spin tail's class and the p95 inside the 2 ms
scheduler-jitter class. The measurement lane's millisecond honesty
is untouched — the estate claims the wait, never the measurement.

### How much does the player cost?

The resource contract's numbers, measured on CI every push: idle CPU
under 1% of one core, sustained CPU under 5% at the LTS keystroke
schedule, the RSS ceiling at its first-contract value with the
measured calibration datum printed in the report. Verified by:
.github/workflows/resource-contract.yml and the supermassive idle
witness.

## The CI lane (the proof-first habit)

### How do I know it works before I try it?

You do not have to trust anyone: the oQs Guard fleet runs the
REAL binary against a REAL kernel on every push — the proof battery
(attach/on/letters/pixels/burst), the static key-domain audit,
the resource contract session, the
supermassive whole-chaos lane, the KVM kernel matrix (6.6/6.8/head
and 6.12-rt full batteries, 5.4/5.15/6.1 refusal witnesses), and
the arm64
cross-arch battery. Every lane's findings stay in the run log.
Verified by: the run logs themselves — each lane's verdict line is
greppable from its job.

### Can I run the proof battery locally?

Yes, on a root lane:

```bash
sudo python3 scripts/proof/nightproof.py \
    --binary target/release/zenictra --user "$(id -un)"
sudo python3 scripts/resource-contract/resource-contract.sh session \
    --binary target/release/zenictra --user "$(id -un)"
./scripts/supermassive/supermassive-test.sh --full \
    --binary target/release/zenictra
```

The rootless self-tests run anywhere:

```bash
python3 scripts/proof/audit_keys.py
python3 scripts/proof/audit_keys.py --config ~/.config/zenictra/zenictra.toml
python3 scripts/resource-contract/resource_contract_selftest.py
./scripts/supermassive/supermassive-test.sh --self-test \
    --binary target/release/zenictra
```

Verified by: this session's own runs — the selftest battery (24
checks) and the supermassive self-test (15 probes) both ran PASS on
the built release binary before the lanes were committed.

## Development

### Which dependencies does the root crate carry?

aya, clap, nix, sha2 (the tree's one SHA-256: the settings seal,
the executable digest, the owner mark), libc, and the wayland client
stack — no serde
anywhere first-party (the ban is enforced by deny.toml by name and
by scripts/gates/check-dep-bans.sh across every lockfile), no
tokio, no runtime beyond the process. Verified by: the serde gate
in gate-keepers section 8 and the static battery's lockfile probe.

### Why does the build need nightly?

The eBPF object is a separate crate on a dated nightly pin building
to `bpfel-unknown-none` with `-Z build-std=core` — the stable root
never enters the nightly path; build.rs stages the object through a
nested, env-cleaned lane. One command stages both:
`./scripts/dev/bootstrap-ebpf.sh`. Verified by: ci.yml's two lanes
and the boundary law in RULES.md.
