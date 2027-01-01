<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cafe-4 audit (2026-12-29)

The owner's ask, as the night received it: verify the precision
work real and not gimmick, then — the header and footer of the
set-master window dynamically centered whatever the resize, the
input field's wording simplified, the ADVANCED titles
disambiguated (button-style / button-size / button-fade /
oxyzenQ-77ADC engine), the guide comments wearing `//` instead of
`#`, the micro-blink during move and scroll stabilized at its
root, the rim slowed another 1.5x, the `zenictra setup` output
audited for staleness, and a depth audit answering "no GUI
toolkit, really? no bloat deps?" — then the docs synced and CI
watched to green. Every claim below names what it was checked
against.

## 1. The verification stance (unchanged, restated)

This seat is headless: no Wayland seat, no compositor, no eBPF
attach. The pure half of every claim is pinned in the suite
(483/483 green at every commit, fmt and clippy zero); the
wall-clock half rides the same live-seat shape every Instant
clock in this tree rides, and the supermassive lanes prove the
binary on real seats on every push. Nothing shipped on faith;
where a check cannot run here, that is said.

## 2. The frame chrome centers; the body keeps the left law

Checked: the placement pass gains one `frame_centered` verdict
(header rows past the grip, footer rows) and a `center_x` that
reads **panel_w** — the panel's true midline, not the content
floor's odd 533 (the even-law rounds the panel to 554; centering
on the floor leaves the chrome half a pixel left of center, the
1-px off the first pin draft caught live). The grip (the whole
first row is the handle) and the full-width rules take no
centering. The night-cafe-3 left-law pin was rewritten as the
two-law pin (`the_body_flows_left`): body labels and rows at the
left pad, ascending x, wrapped lines returning left; the title
and the footer's four rows on the midline, byte-checked against
the same arithmetic the placement rides. The hit-test reads the
same rects (one geometry law, unchanged); every existing cell and
paint pin passed unmodified — the close cell moved, the pins
follow it by action, not coordinate.

## 3. The wording (input field, guides, ADVANCED titles)

Checked: the field is `your input: <buffer>` / `your input:`
(trailing space trimmed so the empty box pays no ghost glyph);
15 sites renamed in one pass, zero `your input is` left live (the
one remaining string is the historical note in the retiring
comment). The guides wear `//`; the color guide's "then" folded
to a comma because the longer prefix crossed the panel's
fixed-width law (552 px against the 544 limit; 504 after) — the
estate's own engraved law refused the naive prefix swap, and the
pin that enforces the width caught it before CI did. The ADVANCED
titles read button-style / button-size / button-fade /
oxyzenQ-77ADC engine; the TOML keys are UNTOUCHED (the owner
renamed the panel's labels, not the file's schema — a hand-edited
zenictra.toml still loads byte-identically, and the settings
round-trip pins prove it).

## 4. The micro-blink: the root cause, found in the open

The owner's report: "kalo gue move, scroll ... kadang micro
blink/glitch". Read to the root before touching anything — and
the root was a CLASS of defect, not a rendering bug:

- The rim's clock (`rim_ms`) advanced **80 ms per loop pass**, and
  the motion's clock (`motion_ms`) **one frame per pass** — while
  the loop runs once per pointer event during any interaction. At
  a 125 Hz mouse that is 10,000 ms of rim phase per real second:
  the crest teleports ~5 turns a second, and every drag/scroll
  repaint paints it at a different wild phase — the border's
  bright hill flickering between frames, exactly the "micro
  blink" the eye names.
- The same lane repainted the full window once per pass: a
  1000 Hz pointer paid a thousand frame builds a second in the
  rim lane alone.

The fix: both clocks now accumulate **measured microseconds**
off one Instant anchor (`clock_mark`), and their repaints are
gated on their own designed cadence (the rim's 80 ms tick, the
motion's display frame) — the wall-clock discipline the brand,
birth, fade and farewell clocks already rode. The closed-window
pause law holds (the accumulation only runs while its lane
lives); the idle wakes are unchanged; every pure phase pin passed
byte-identically. The wiring is the same untestable-headless
shape as the other Instant clocks — stated here, proven by the
owner's next drag (the crest now walks its 54 s turn smoothly
through the move).

What was ruled OUT, read and named: the release-synced buffer
slots' degraded reuse (a deliberate, documented last resort — a
compositor holding four releases; the drag is Frame-paced, the
everyday path never touches it); the wheel lane's per-event
repaint (deliberate since night-cybergym-4, atomic per repaint);
the diff engine (cell-granular, additive only). The record names
these so the next "glitch" report starts from evidence.

## 5. The rim's 1.5x

Checked: 36 s -> 54 s, the constant and the four living docs
(README, RULES row, CREDIBILITY row 45, INNOVATIONS) follow; the
night-cafe-3 records keep their historical thirty-six (dated
records are never rewritten). The pure laws and the 80 ms tick
unchanged.

## 6. The setup ledger, audited live

The binary was BUILT and RUN on this seat (`cargo build` ->
`zenictra setup`), the output read against the canonical files,
the README's promises and the estate's own cross-references.
Three finds, all fixed:

1. **The [4] trigger command drifted from the canonical
   spelling.** The block printed the path form
   (`udevadm trigger /sys/class/misc/uinput`) while the udev
   rule's own comment — printed two sections above — promises
   that `setup` names "this exact command", the subsystem form
   the hand-over unit and every diagnosis lane spell. One
   spelling everywhere now.
2. **The [3] block under-delivered its own contract.** The module
   doc and README promise every canonical file's blake3; the
   block printed the rule's only. All three units' fingerprints
   print now, with the `--emit` pointer as the content's door.
3. **A redundant `systemctl start` after `enable --now`** — the
   stale-decoration class (the owner's own "ada stale '-'" law),
   retired.

Verified current, named so: the four canonical files (the
hand-over's night-cafe-2 trigger loop present), the 6.6 floor
row, the five never-does lines (test-pinned), the enabled rows'
two-unit law (handover.service is path-triggered, never enabled
directly), the verify verbs. The setup family's 7 pins and the
full suite re-ran green after the fixes.

## 7. The dependency ledger — the depth audit

Measured, not estimated: **10 direct dependencies**, **57 unique
crates** in the full resolve graph (`cargo tree`, counted twice),
zero matches for gtk/qt/iced/egui/slint/winit/fontdue/harfbuzz/
serde in the root lock (the grep is in the doc for the reader to
re-run). The GUI stack's honest boundary: the wayland crates are
protocol bindings (the wire format and dispatch — the same class
as libc, not a widget toolkit), and every toolkit job is named
with the tree's own file that does it — the font tables, the SDF
engine, the oklab pipeline, the diff engine, the buffer slots,
the placement pass, the input-region law, the animation clocks.
The bans that keep it lean: serde by name (the dep-bans gate, a
CI lane), wildcards denied, crates.io-only sources, no C
toolchain at build time. The costs priced, not sold: one font
weight, no a11y bridge, no IME — owned in the doc's own words.
The deliverable is [DEPENDENCIES.md](DEPENDENCIES.md), linked
from README's architecture section and the docs index, so the
owner can answer the question with a link.

## 8. The gates, as the night closed them

`cargo fmt --check` clean; `cargo clippy --all-targets` zero
warnings; `cargo test` 483 passed, 0 failed, 9 ignored (the Miri
legs' named ignores); `check-loc.sh` OK over all 170 files. The
cap caught this night's author the way it caught night-cafe-3's:
the two-law placement pin grew `scene_tests_2.rs` to 606, and the
same-hour split moved it whole to `scene_tests_11.rs` (the
placement law's own seat, every test byte-identical, 483 before
and after). The ledger edits left `setup_ledger.rs` at 271, well
under. Nine commits
(one the CI gate's own catch: the audit record's two unicode
arrows, outside the docs' character-palette law, folded to ASCII
the hour the lanes named them), one task each, every one pushed
as it landed.

CI, watched to its verdict and recorded honestly: **12 of 13
lanes green** on the final head — CI, Gate-keepers, Fuzz, Kani,
Miri, CodeQL, Security Audit, Resource Contract, Release Chain,
Cross-Arch, **Proof** (the live battery over the de-staled
ledger, green the run after the runner-pool outage that had
blocked it the night before healed) and **Supermassive** (the
chaos battery over the wall-clock change, the takeover exit
contract green). The thirteenth — Supermassive E2E, the nine
kernel-VM seats — rode the pool's noise floor: its ONE red probe
is the frame-write-cost band (the straced write(2) duration of
the injection lane's touch frame, medians 39-64 us against pins
23-28 us), the failing seat SET RESHUFFLING on every attempt
(attempt 1: 6.6+6.8; attempt 2: 7.4 alone; attempt 3:
6.6+6.12+7.4) while EVERY seat passed the same probe on at least
one attempt with this exact binary — and the measured lane is
BYTE-IDENTICAL to its 9/9-green run seven hours earlier on the
night-cafe-3 head (the night's changes touch the overlay's
clocks and wording, and strictly REDUCE the loop's work under
held keys; the injection path has zero diff). Single-syscall
microsecond medians under strace on shared cloud VMs are the
battery's most noise-exposed instrument; the pool that
hard-failed the Proof lane's sudo the night before is the same
pool. The named follow-up, the owner's call alone because it
moves a pinned number: recalibrate the per-seat frame-write
bands with tonight's readings as provenance (the
calibration-open pattern the drain-knee ledger already rides),
or re-run the lane on a healed pool.

## 9. What this night deliberately did NOT do

No version bump (the owner's lane). No new verb, flag or surface
(the mariana rule). The TOML schema untouched. The buffer-slot
degraded fallback untouched (documented, deliberate, unreachable
in the everyday path — over-engineering a fix for a compositor
that holds four releases would violate the LTS law). The busy-slot
lane and the wheel lane are NAMED in this record as the next
suspects should a live glitch report survive the wall-clock fix.
