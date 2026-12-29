<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cybermaster-2 — the audit record (2026-12-30)

The owner's asks, as the night received them: (1) verify precision
works or is a gimmick - honest, complete, proven, never
over-engineered; (2) the tool-chain probe - test a commit first,
and if a vendor's `Co-Authored-By` rides it, disable it and test
again; the commit shape is the owner's own (`Signed-off-by` + the
oQs-7.1 cosmic trailer, pure English); (3) "rename total
'set-master control' -> 'oQs-control'"; (4) the CI flake
mitigation - the band rules approved for fixing so the range is
not over-tightened, dynamic but still strict, inside the laws that
stand; (5) the docs synced and the CI watched to its last row.
Every claim below names what it was checked against.

## 0. The session check, the tool-chain and the trailer gate

A fresh sandbox: the clone, the owner's identity, `commit.gpgsign`
false, the fine-grained credential in git's credential store
(never echoed, never in a remote URL), `git ls-remote` verified,
the `.gitignore` law read whole (nine of nine patterns present,
no secret-like path staged). The hooks inventory found nothing
beyond the repo's own pre-commit gate: no `prepare-commit-msg`, no
`commit-msg`, no commit template, no wrapper on PATH, no
`/etc/gitconfig`, no profile machinery - `GIT_EDITOR=true` the
only `GIT_*` variable. The one writer of a commit message under
this tool-chain is the text handed to git; the agent's own
instruction was the only source that could have appended a vendor
line, and the owner's instruction overrides it.

The empirical probe ran twice. The first was INVALID and is named
so: the scratch file matched `*.tmp` in `.gitignore`, `git add`
refused it, no commit formed and the "identical" reading was the
previous head's message. Redone with a staged file through the
repo's own gate: the message came out byte-for-byte the supplied
text, zero vendor lines, one owner `Signed-off-by`, one owner
co-author trailer.

The disable is now structural, not a promise. A `commit-msg` shim
joins the pre-commit shim under the one `core.hooksPath` wiring;
the verdict lives in `scripts/gates/check-commit-trailers.sh`:
git's own trailer parser reads the message, every trailer line of
any key is matched against an anchored denylist of vendor
identities (a display name, an address at a vendor domain), one
match refuses the commit with the line named. Prose naming the
vendor passes, a human co-author passes, a message with no
trailers passes (the DCO lane owns that law). The table is a
denylist by design - syntax cannot tell a human co-author from a
vendor, and an allowlist would refuse the owner's own earlier
identities. Proven: the fixture matrix 10 passed, 0 failed, riding
gate-keepers section 0 on every wholesale run; end to end, a real
commit carrying the planted vendor line was refused with HEAD
unchanged and the owner's shape landed with both trailers parsed;
and the fleet's Gate-keepers lane read GREEN on the gate's own
push (`4b7f87b`). RULES.md carries the law row, CONTRIBUTING.md
the commit shape.

Two findings reported, not silently fixed: TWENTY commits already
on main (2026-12-29, 15:02 to 22:55 - the night-frontier-Z16/Z17
and night-cafe-8 heads) carry the vendor line. History is not
rewritten here (the owner's law, and the ruleset blocks force
pushes); the owner decides. And the commit message helper this
night used refuses any push whose formed commit fails the gate or
carries a trailer shape other than the owner's.

The toolchain this sandbox lacked was installed and pinned rather
than excused: stable 1.98.1, the dated nightly, bpf-linker 0.11.1
and b3sum 1.8.7 (both digest-verified the way CI verifies them) -
so `cargo test` ran on this machine, not only in CI.

## 1. oQs-control - the control surface renamed whole

The sweep classified every occurrence before a byte moved, the
night-cybermaster-1 precedent's law: the LIVE tree carries the new
name, the dated records keep the old spelling.

- LIVE, renamed - 119 replacements over 53 files, one commit
  (`dae7f99`): the window's title (`zenictra oQs-control`), the
  daemon's spoken strings with their proof-battery selectors in
  lockstep (`pr_edit.py`'s session rows, `pr_window.py`'s
  window-saved match), the Rust comments, the test pins (the font
  lane's glyph coverage, the label-fit law's width pin, the banner
  pins), the example config, README, and the live docs (GLOSSARY
  with the rename's date and lineage, FAQ, CREDIBILITY, ENGINE,
  DEPENDENCIES, WAYLAND_LEVERS, RULES).
- DATED, untouched: the CHANGELOG's sections, the audit records,
  the innovation ledger's dated sections, the docs index's dated
  lines, the latency ledger's dated paragraph - and the owner's
  own quoted words, five lines kept verbatim (the Indonesian
  backdrop asks in three files, the night-compact-1 ask in two).
- Two catches the local toolchain made that a string sweep alone
  would have shipped: the README's title was split across a line
  break, so the phrase rule missed it and the bare rule produced
  "oQs-control control" - found by a whole-tree scan for the
  redundancy across newlines and fixed; and the label-fit test's
  width pin (486 px = 27 characters at 18 px) moved to the
  measured 360 px (20 characters), rustfmt re-wrapping one line
  that now fit.

Proof: the suite read 517 passed, 0 failed, 9 ignored before the
rename and the same after; `cargo fmt` clean; clippy clean under
`-D warnings`; the eBPF crate's fmt clean; codespell over the
whole tree clean; gate-keepers sixteen of sixteen; `build.sh
check-all` green (the audit and deny lanes skipped honestly - not
installed here). The fleet on `dae7f99`: eleven lanes GREEN
including CI, Proof (the renamed selectors against the real
lifecycle), Gate-keepers, CodeQL and arm64; Kani, Supermassive and
the E2E were cancelled in flight by the next push, their bytes
every later window's own.

## 2. The write row's band - calibrated from the logged population

The offender, read from the fleet's own logs: the frame write cost
row, red on one to three E2E seats of every push from 07:12 to
20:20 on 2026-12-29 on byte-identical product code, every witness
source calm - and the last day-one window's two green seats sat ON
the bands' edges.

The cause, measured, not argued: sixty calm-witness write medians
logged in the latency ledger (its three dated tables, the prose
readings, the `92da057` window) read 18..66 us, median 43.5, sigma
11.4 - and 51 of the 60 (85 percent) fell OUTSIDE the band of the
line they were read on (top edges 33..40). The day-one pins were
the calmest day's floor baked as a fine drift signal; the fleet's
envelope is three times wider. With five battery seats a push, a
band that refuses six readings in six cannot be green.

The calibration is the ledger's own retune lane - a calibration
rides LOGGED readings with their provenance, never a red - and the
owner approved it: pin 44 (the population's median, itself a
logged reading), band 35 (three sigma, rounded up): 9..79 on every
pinned line, pooled. What it keeps: the row is the
gross-regression sentinel (80 us and past is red; under 9 is the
instrument shape). What it costs, stated: a drift inside the
envelope is not this row's to catch.

**Evaluated and refused, with its numbers.** The owner's word
"dynamic" was taken seriously: a per-window band centered on the
instrument's own reading (the straced-against-untraced press
contrast, measured every window) was fitted against the
twenty-three individually logged pairs - Pearson r = 0.81, so the
physics is real (the same host handoffs inflate both) - but the
fitted line leaves residuals of -11..+20 us: a tenth to a third
tighter than the pooled band over the same population, at the
price of a one-day, 23-pair model whose slope the naive handoff
count does not predict. Marginal gain, real model risk: refused,
and recorded in the ledger so the next calibration does not walk
it blind. The truly fine signal needs a cheap-syscall tracer
baseline, and none rides the trace today (the ring is an mmap'd
ring buffer polled by fd).

Proof: the seat-load dry-run replays the whole logged population
through the real table and the real arbiter - every logged reading
in band on its own line and on every line; a write one past the
top edge, a doubling of the pin and the host lane's loaded 176 us
red under a calm witness, never re-sampled; the instrument shape
red; the band deciding to the microsecond on both edges; the
day-one bands' refusal of 51 of 60 read back as the cause. Ninety-
five controls green (72 before). The arbiter untouched. The
deliver pins, the witness tax pins and the witness thresholds
unmoved.

**The fleet's verdict (`b96c3ae`, read to every seat's last
annotation row):** the write row PASSED on all five battery seats
against the calibrated band - 6.8 at 33, 7.4 at 25, the archive's
head at 44, 6.6 at 32, 6.12-rt at 32 us - and the bare-metal host
lane read 20 us green (161 probes). Twelve of thirteen lanes
GREEN. One seat was still red, on another row: the witness tax
read -7 us on the archive's head against the band's lower edge
(-6..6). The next section is that finding.

## 3. The witness tax judge's lower edge - the law made whole

The physics row on that seat published the noise-floor finding
("published never red"), and the judge row beside it failed the
same reading with the words "the drift is named here the push it
moves". The law and the judge disagreed: RULES.md's witness-tax
row and the witness tax ledger both say a NEGATIVE reading is the
noise's shape, never physics, never a red - and the judge still
bit every negative with the band's lower edge. The fleet read that
red five times in two days on noise alone (-12 and -7 against 0
+- 6 on the 7.0 seats, -8 on 7.4, -3 against 4 +- 6 on 6.8 twice).
The estate's own dry-run had claimed "never red" over a reading of
-2 inside a band of -10..10: the control had never met the edge it
was proving - the gimmick the owner's first ask names.

The judge now passes a negative with the noise-floor finding in
its row (published, never silent); the upper edge is whole (the
first-swing class keeps its red) and the forcing row is whole. No
pin, no band width moved. Proven on the fleet's own shapes through
the real judge: -7 and -12 on 7.0 and -3 on 6.8 pass with the
finding in their rows; 7 and 11 past the upper edges stay red; the
planted +40 stays red; the unpinned line stays the forcing red.
Every one of the fourteen local dry-runs green; gate-keepers
sixteen of sixteen.

## 4. The storm dry-run repaired

Running every dry-run over the calibrated table found
`dryrun-storm.py` dead before its first control -
`_drain_floor() missing one required positional argument: 'since'`
- on the committed head too, so not the calibration's. The drain
floor gained its window at night-cybergym-3 (letters at or after
the injection began are the drain; the player's banner letters are
not) and the dry-run's four calls never followed; no CI lane runs
the dry-runs, so the break stood a week. Repaired, and the window
is now a proven control (a banner ahead of the injection leaves
the floor at 16 keys/s; the same window opened before the banner
reads 19 - the control that can fail). DRY-RUN: PASS.

## 5. Findings reported, not silently fixed

- The twenty vendor-trailer commits on main (section 0): the
  owner's decision; a history rewrite is the one path this night
  is forbidden to take.
- The witness tax's UPPER edge stays as it was: its ten unbiased
  log readings top out at 6 against edges of 6..10, the positive
  first-swing class (7, 11, 15) the witness tax ledger already
  records - thin, never a population. If it keeps biting, that
  ledger's own retune lane weighs it.
- The deliver pins are off-center (7.0's pin reads 22 against
  readings of 2..7 us) but every logged reading sits inside every
  line's band - an observation, not a retune.
- ruff's two pre-existing findings on the witness module and its
  dry-run (an import order, an unused model variable) - ruff is
  not a gate; left.
- The docs index gap the previous night named (the 2026-12-29
  records without index lines) stands as the estate's own task.

## 6. The fleet

Every push of the night was verified against `origin/main` before
the next began. The windows the superseding pushes cancelled are
never called green; the bytes each cancelled window carried are
every later window's own. This record rides the night's recording
push; its window is watched to every seat's last annotation row
and its readings land in the latency ledger's evening table by a
follow-up docs-only push - the pattern the previous night kept.

The recording push's window (`875fb38`, read to every seat's last
annotation row) answered WHOLE: ALL THIRTEEN LANES GREEN - zero
failures, zero cancellations, the conclusion distribution read from
the API itself - the first all-green window since `fe3d9c4` the
evening before. The write row read green on all five battery seats
(6.12-rt at 56 under an elevated witness, in band on the first
window - the ordinary pass, no re-sample; 6.8 at 33; the archive's
head at 25; 7.4 at 25) and the host lane at 20 us. The 6.6 seat read 72 us (max 89) with every
witness source calm: the highest write median ever logged, six past
the calibration population's own maximum, inside the calibrated
band by 7 us and red under the day-one band - the envelope the
population named, read one window wider, and the calibration's
margin carrying it. The witness tax read 1, -4, 3, 1 and -1 us
across the seats, the -4 riding the lower edge the night retired.
The CI watch is closed: all passed, all green, on the bytes that
carry every one of the night's six commits.
