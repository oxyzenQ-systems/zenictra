<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cafe-9 audit (2026-12-29)

The owner's asks, as the night received them, after night-cafe-8's
second landing: (1) the tool-chain itself — check the git sandbox's
default and override hooks with a TEST commit, and if any commit
comes out carrying a foreign `Co-Authored-By` trailer, that injector
is disabled before anything touches main, then tested again (the
disable must be proven, not claimed); (2) the set-master window's
drag — the **adaptive-oQs-v7 method** (the owner's own name): a
grip hold self-freezes the window's heavy effects after a 200 ms
confirm, the move rides cheap, and the unfreeze waits 200 ms past
the release; the point is the move's overhead, the blink-move bugs
and the glitches the maintenance cost keeps paying for; (3)
codename-storm's color — still gold, should be **cyber storm violet
purple**; (4) the boot setup — CI's lane passes but the owner's real
machine still read `cannot open /dev/uinput: Permission denied`
seven minutes after boot with the rule and both units installed:
the boot hand-over is a gimmick somewhere, find and fix it. Every
claim below names what it was checked against.

## 0. The trailer probe — the injection points, read and tested

The ask: verify with a commit, not with an inspection alone. The
inventory first: the repo's `core.hooksPath=.githooks` carries ONE
hook (`pre-commit`, the gate) — no `prepare-commit-msg`, no
`commit-msg`, so nothing in the repo can rewrite a message (a
pre-commit hook runs before the object exists; it can only reject).
No `commit.template` anywhere (repo, global, system). No `GIT_*`
message machinery in the environment (only `GIT_EDITOR=true`). The
foreign `Co-Authored-By: Z CLI <noreply@z.ai>` trailer the owner
saw therefore had exactly one injector: the assistant's own hand,
following an out-of-repo instruction — the instruction the owner's
word retires this night. The empirical probe, twice:

1. A scratch repository in `/tmp` (`git init`, the owner's
   identity, `git commit -F -`): the produced message is the
   supplied text byte-for-byte — zero injected lines, zero
   trailers, `grep -c z.ai` = 0.
2. The repo's own hook path, on a throwaway branch inside the
   clone (never main, never pushed): the pre-commit gate ran its
   full sweep (the version mirror, the staged permissions, the
   actions-pin report) and the message came out byte-for-byte the
   supplied text again — zero injected lines, `grep -c z.ai` = 0.

The disable is therefore structural, not a config flip: the only
writer of a commit message under this tool-chain is the text handed
to `git commit -F -`, the repo's hooks cannot append, and the
out-of-repo instruction is retired by the owner's own word. Every
night-cafe-9 commit carries the same post-commit check before its
push: `git log -1 --format=%B | grep -c z.ai` must read 0. The
owner's trailer (`Co-Authored-By: oxyzenQ-zenlysiumZV1 (100T-p
custom neuralnet) <noreply@oxyzenQ-zenlysiumZV1.private>`) rides
every commit from here on; the night-cafe-8 heads keep their
historical trailers in place — no history rewrite (the ruleset's
own law: never, revert only).

## 1. codename-storm — the storm violet, the gold retired

The owner's word: "codename-storm is still gold, it should be cyber
storm violet purple." The first landing read the ask's "golden x
storm violet" as a gold start (#FFD700) into a violet dark; the
revision retires the gold. The start is the W3C CSS Color Module's
**darkviolet #9400D3** — a source whose value IS its measurement,
the same standard the first landing used for the gold — walking
into **#24122B**, the end that never moved: it was darkviolet's own
hue at true dark all along, so the revision makes the WHOLE pair
one violet family (HSL 282, 100%, 41% into 282, 41%, 12%).

The distinctness, measured before the byte moved: **oklab dE 0.118
against oQs's #A855F7** — above the row's smallest gap (the Tron
pair's 0.080), byte-distinct, and the violet the pair walks is one
hue-family step from the brand's 270.7 (282 against 271) while a
quarter of lightness below it: two seats on the purple family that
read apart on the panel. The alternatives were computed and refused
for cause: blueviolet #8A2BE2 (dE 0.095 — too near the brand),
purple #800080 and rebeccapurple #663399 (dE 0.2+ — muted, less
cyber, rebeccapurple hue 270 = the brand's own hue), electric
violet #8F00FF (dE 0.103 — vivid but no named standard behind it).

Pinned: the storm bytes `#9400d3` -> `#24122b` (the settings pin),
the dark-end law over ALL (the end's 17.55:1 and 12% lightness are
the old numbers — the end never moved), the theme row of eleven.
The instrument's named-colour section carries the revision with the
history (darkviolet the start; the gold's derivation line still
printed, labeled retired). README's pill list, RULES's theme row,
CREDIBILITY row 69 (rewritten) and row 71 (added) carry it.

## 2. adaptive-oQs-v7 — the drag confirms itself before it spends

The owner's report: the set-master's move still reads heavy, fast
or slow. The overlap was measurable, not mysterious: the rim's
ambient lane (31 full scene renders a second, night-cafe-8's own
tick) ran BESIDE the drag's paced move paints (one per frame
interval) — during every drag the render budget paid for both.

The method (the owner's own name, the owner's own numbers): a grip
hold crosses **200 ms** and the window SELF-FREEZES — the rim's
clock stops (the crest holds its place), the ambient beats stop,
every heavy effect stands still — and the move rides the paced
paints alone. The release is not an instant life: the freeze holds
**200 ms** past it, then the window lives again. A hold inside the
confirm window is a click, never a move intent: nothing froze at
all. The state machine is PURE — `freeze_step(frozen, press_at,
release_at)` at one instant, pinned by five freeze pins (the
confirm's edge, the lag's hold and clear, the quick hold's
no-freeze, the owner's two numbers pinned as constants, the stale
confirm's irrelevance while frozen). The wiring is thin and named:
the grip press arms the confirm clock, the settle closes it (and
records the release clock only when frozen), the scene's clock lane
steps the machine every pass, and the rim's arm gates on the
verdict.

The A/B, measured (release build, this seat, the real sheet
rendered headless, one simulated 10-second drag at the real
cadences — 61 move paints + 31 rim beats a second unfrozen, the 61
alone frozen): the unfrozen drag spent **1,590.8 ms** of render,
the frozen drag **1,058.1 ms** — **the freeze hands back 532.7 ms
per 10 seconds of dragging, 33% of the drag's whole render
budget**, the rim lane's own share. The scope, stated: the freeze
takes the window's heavy effects, never the move — the paced move
paints, the park and the save ride untouched (the window must
track the cursor; the kesetrum fix's law stands); the overlay's
bubble motion is the overlay's lane, not the window's, and rides
as it always did. The maintenance point is the owner's own: the
overlap this retires is the shape the blink-move bugs and the
glitches fed on.

## 3. The boot hand-over — three holes in the one-shot, one self-healing lane

The owner's real machine, seven minutes after a boot: the rule
installed, both units installed, and `zenictra on` still read
`cannot open /dev/uinput: Permission denied` — while CI's lanes
passed. The gap is structural, and the old unit carried three holes
that compose into exactly that reality:

1. **The trigger hung on ExecStartPost** — and systemd SKIPS
   ExecStartPost when the main command fails. Any failed attach at
   the hand-over spent the whole boot's shot: no trigger, no ACL,
   and the refusal's remedy typed by hand.
2. **The old loop verified nothing** — six triggers over twelve
   seconds, success reported unconditionally. A trigger landing
   before logind marked the session seat-active grants NOBODY (the
   uaccess builtin asks logind for the active seat user at event
   time), and the unit called it done.
3. **A spent or failed hand-over never re-fired** — the start
   limit would have bricked the path unit's re-arm loop, so the
   real login got nothing.

The unit now runs ONE shell that owns the whole flow (the attach's
exit code rides through — a failed hand-over is visible, never
swallowed — and the VERIFY-AND-LAND loop runs regardless of that
exit: the ACL's landing must not depend on the pins' state and the
pins' hand-over must not depend on the ACL's). The loop: trigger
udev, then test the REAL grant — each desktop-uid runtime dir under
`/run/user/[1-9]*` is resolved through getent and its user opens
the node read-write via `setpriv` + faccessat, the kernel's own ACL
arithmetic (the same real-open law the doctor lane carries, run as
the user the grant is FOR — never a file-format guess, never
getfacl's optional package), sleep two seconds, repeat. Ten rounds
(~20 s) then exit non-zero with the remedy named — and
`StartLimitIntervalSec=0` lets the path unit's re-arm re-fire the
unit (paced by the loop's own runtime) until the session is
seat-active and the grant holds. The spent-shot is retired: the
hand-over now heals until it lands, and the grant itself is never
weakened (no group, no mode change — the loop only re-applies the
installed rule and VERIFIES it).

The proof, run in a mock sandbox this night (the loop's own script
text, its absolute paths swapped to a temp tree, a fake udevadm
landing the grant marker on its third call, a fake setpriv reading
the kernel-verdict marker, a fake getent): the landing case exits 0
with the verified-grant line; the never-lands case exhausts its ten
rounds and exits 1 with the remedy named; a failed attach (rc 7)
rides through as exit 7 while the loop still ran its rounds. The
honest limit: this sandbox cannot boot a real desktop under logind,
so the real-machine acceptance is the owner's next reboot — the
fix removes the three failure modes by construction (the trigger
no longer depends on the attach's exit, the landing is VERIFIED
before success is reported, and a not-yet-landed unit re-fires
instead of spending), and every earlier CI lane still exercises
what it can. The new unit ships through `setup`/the installer's
own include lane — one re-run installs it.

## 4. The fleet

The landing head (`baf3c13`) read twelve of thirteen lanes green
(CI, CodeQL, arm64, Fuzz, Gate-keepers, Kani, Miri, Proof,
Reproducible Release Chain, Resource Contract, Security Audit, the
Supermassive host lane) and the E2E's 6.12-rt seat red on the
ledger's own row — the frame write cost, 66 µs against the pin 26
(band 14..38) — with the witness NAMING the load itself this time:
PSI some avg10 1.20%, at or over the 1% line, the pressure visible
in the class's record for the first time. The night's three
product changes touch the scene's theme data, the drag's state
machine and a systemd unit — not one byte of the tap, the touch
lane or the batteries — so the red is the fleet's load, now read
aloud by the witness; no band moved, no re-sample; the ledger's
evening table carries the row.

The recording window (`56ca25d`, docs-only, read 15:59 — the
landing head's own product bytes) carried the rotation one seat
further: twelve of thirteen lanes green again and the E2E's two
seats red at once — 6.8 and 7.4, the tenth window's double-seat
shape back — the write row on both (35 µs against the pin 23, band
13..33, two µs past the edge; 52 µs against 23, band 11..35), every
witness source calm this time (steal 0.00%, wait share 0.01, PSI
0.37% and 0.49% — under the 1% line the landing window crossed),
and the 6.12-rt seat that carried the landing's red back inside
its bands. The loaded-seat class's own rotation, read on docs-only
bytes: no band moved, no re-sample; the ledger's evening table
carries the row.

The follow-on window (`b21eb6e`, docs-only, the landing head's
own product bytes, read 16:37) unwound the double seat to one:
the E2E's 6.8 seat back inside its bands (it read two µs past the
edge the window before) and 7.4 alone held the class's row — the
frame write cost, 50 µs against the pin 23 (band 11..35, max 111),
every witness source calm (steal 0.00%, wait share 0.01, PSI 0.49%,
the tracer's own perturbation 446 µs). Twelve of thirteen lanes
green; the rotation the loaded-seat class predicts, unwinding
seat by seat; no band moved, no re-sample; the ledger's evening
table carries the row.

The second follow-on window (`807844e`, docs-only, read 16:48)
moved the rotation again: the 7.4 seat back inside its bands (50
the window before) and the archive's head alone held the class's
row — the frame write cost, 38 µs against the pin 25 (band 13..37,
ONE µs past the edge, max 65), every witness source calm (steal
0.00%, wait share 0.03, PSI 0.52%, the tracer's own perturbation
477 µs). Twelve of thirteen lanes green; the readings converging
on the bands window by window (66, 52/35, 50, 38) — the loaded-seat
class draining with the hour; no band moved, no re-sample; the
ledger's evening table carries the row.

The third follow-on window (`06710c9`, docs-only, read 17:00)
brought the wave back two seats wide: the archive's head that read
ONE µs past the edge went green, and 6.8 with 6.12-rt held the
write row instead (40 µs against 23, band 13..33, max 44; 41 µs
against 26, band 14..38, max 78), every witness source calm (steal
0.00/0.03%, wait share 0.01, PSI 0.26/0.95%, the tracer's own
perturbation 293/431 µs). The evening's load waves, it does not
drain linearly — the night-cafe-8 shape read again on the landing
head's own docs-only bytes; no band moved, no re-sample; the
ledger's evening table carries the row.

The fourth follow-on window (`52606b4`, docs-only, read 17:12)
narrowed the wave back to one seat: the 6.12-rt back inside its
bands and 6.8 alone held the write row — 39 µs against the pin 23
(band 13..33, max 107), every witness source calm (steal 0.00%,
wait share 0.01, PSI 0.28%, the tracer's own perturbation 383 µs).
Twelve of thirteen lanes green; the class holding the same row it
always holds, on the landing head's own docs-only bytes; no band
moved, no re-sample; the ledger's evening table carries the row.

The fifth follow-on window (`c59d8eb`, docs-only, read 17:22)
moved the rotation's seats again: 6.8 green, 6.6 holding the
write row at two µs past the edge (42 µs against the pin 28, band
16..40, max 51), and 7.4's red moved to the witness-tax row (-8 µs
against the pin 0, band -6..6 — the first-swing class the witness
tax ledger records, beside a green write row), every witness
source calm on both (steal 0.00%, wait share 0.00, PSI 0.24%).
Two documented classes sharing one window; the wave still
rotating on the landing head's own docs-only bytes; no band moved,
no re-sample; the ledger's evening table carries the row.

The sixth follow-on window (`af667c7`, docs-only, read 17:35)
was the window the estate's own gates caught this hand: 7.4's
write row read 37 µs against 23 (band 11..35, two µs past the
edge, max 73, every witness source calm — steal 0.00%, wait
share 0.01, PSI 0.29%), 6.6 and the witness-tax row back inside
their bands — and two GATE lanes went red on one cause, this
hand's own: the audit's witness-tax paragraph carried the U+2212
minus twice (outside the Latin+English palette the [7] language
gate enforces; the Gate-keepers wholesale lane named it, and the
tap build lane's embedded gate read the same two lines — the tap
itself read 24 passed, 0 failed). The two minuses are now the
ASCII hyphen the rest of the record already uses, and the fix
rides this very recording; the yamllint comment-spacing warnings
the same window carried are the workflows' own pre-existing
warnings, not failures. No band moved, no re-sample; the ledger's
evening table carries the row.

The seventh follow-on window (`0e7d0a2`, docs-only, read 17:50)
carried the charset fix's own verification: the Gate-keepers
wholesale and the tap build lanes back green on the ASCII
hyphen's first push. The E2E wave rose again — 7.4 green, the
archive's head at 50 µs against the pin 25 (band 13..37, max 102)
and 6.8 at 55 µs against 23 (band 13..33, max 140), every witness
source calm (steal 0.00%, wait share 0.01/0.02, PSI 0.69/0.41%,
the tracer's own perturbation 476/479 µs) — the evening's load
still waving across the seats on the landing head's own docs-only
bytes; no band moved, no re-sample; the ledger's evening table
carries the row.

The eighth follow-on window (`9b1ee80`, docs-only, read 18:04)
was the night's last watched window: 6.12-rt held the write row at
50 µs against the pin 26 (band 14..38, max 91) with the witness
ELEVATED again (PSI some avg10 1.10%, at or over the 1% line —
the load named a second time tonight), and 6.8's red sat on the
witness-tax row (-3 µs against the pin 4, band -2..10, the
first-swing class, its write green) — two documented classes,
one wave.

The night's standing state, recorded: the landing head's own
bytes (`baf3c13`'s, unchanged through every recording above) read
twelve of thirteen lanes green in every window of the watch —
ten windows through the evening, the red rotating among five
seats (6.12-rt, 6.8, 7.4, the archive's head, 6.6), never deeper
than two at once, every red on the ledger's documented classes
(the loaded seat's write, the witness tax's first-swing, the load
twice named by PSI at or over the 1% line), every other witness
source calm. The night's one product-side defect — the recording's
own U+2212 — was caught by the [7] language gate, fixed, and
verified by the next window's green gate lanes and by the gate's
own logic run locally over the whole tree. The closure record
(all thirteen lanes green on a single window) is the fleet's to
give: the same ledger's 14:16 UTC window stands as the shape of
the calm that closes it. No band moved, no re-sample, the whole
night through.

The correction the record owes (written the next day,
night-cybermaster-1): the window after the standing state
(`b873ea7`'s own, read 18:16, its verdict pasted by the owner from
the run itself) was misread in the session's closing report —
only the first FAIL annotation was read, and the write row was
called green with the tax alone red. The window's own verdict:
TWO rows red on the archive's head — the frame write cost 53 µs
against the pin 25 (band 13..37, max 115) and the witness tax 7 µs
against the pin 0 (band -6..6, one µs past the edge), every
witness source calm (steal 0.00%, wait share 0.01, PSI 0.59%, the
tracer's own perturbation 550 µs). This makes the night's watched
windows eleven, not ten; the class is unchanged — the red on the
ledger's documented rows, the bytes the landing head's own, no
band moved, no re-sample. The misread is corrected here, in the
record, not edited away: the annotations of a failing seat must
be read to the last row before a window is called.
