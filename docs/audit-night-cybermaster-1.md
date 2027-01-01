<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cybermaster-1 — the audit record (2026-12-30)

The owner's asks, as the night received them: (1) the tool-chain
probe — test the sandbox's hooks with a real commit; if any
foreign `Co-Authored-By` rides it, disable it and re-test; the
commit shape is the owner's own (`Signed-off-by` + the oQs-7.1
cosmic trailer, pure English, commit text and owner quotes
excluded from nothing); (2) the rebrand — "change all existing
name bot like AXP1, gitbot, etc must change to oQs-BW1
(oxyzenQ-systems Bot Work 1)"; "total semua nama
architecture/engine ke ini biar konsisten dan simple sesuai
branding gue" — the old "oxyzenQ-77ADC (Adaptive Dynamic
Curiosity)" becomes "oQs-ZADC (Zenlysium Adaptive Dynamic
Curiosity)"; (3) watch the CI until all passed/green, and update
all docs references to avoid stale. Every claim below names what
it was checked against.

## 0. The session check and the trailer probe

The remote had moved overnight (the deps lane's weekly refresh,
`4d4bc0c` — Cargo locks and the prebuilt manifest only, zero
overlap with this night's files); the correction rebase was
clean. The hooks inventory: the repo's own `core.hooksPath`
gate (`.githooks/pre-commit`, the commit gate) is the ONLY hook
in play — no `prepare-commit-msg`, no `commit-msg`, no commit
template anywhere, no `GIT_*` message machinery (only
`GIT_EDITOR=true`), no `/etc/gitconfig`. The empirical probe
(a throwaway local commit, never pushed): the message came out
byte-for-byte the supplied text — zero foreign trailers, zero
`z.ai` lines. Every commit this night rode the repo's commit
gate (the version mirror, the staged-permissions law, the
advisory pin sweep) and the post-commit trailer check read 0
each time. The disable is structural — the only writer of a
commit message under this tool-chain is the text handed to
`git commit -F -`.

## 1. The correction the night owed first

The session before last closed its report misreading its own
final window: it read only the FIRST FAIL annotation of the
archive's-head seat and called the write row green with the
witness tax alone red. The owner pasted the run's verdicts
(Dragon Guard run 580) — the window's own truth: TWO rows red
(the frame write cost 53 µs against the pin 25, band 13..37,
max 115; the witness tax 7 µs against the pin 0, band -6..6, one
µs past the edge), every witness source calm (steal 0.00%, wait
share 0.01, PSI 0.59%, the tracer's own perturbation 550 µs).
The correction landed as the night's first commit (`9cc5e08`):
the eleventh window's row in the ledger's evening table, the
correction paragraph in night-cafe-9's record, and the law
named — a failing seat's annotations are read to the last row
before a window is called. The misread is corrected in the
record, not edited away.

## 2. The engine re-branded whole — oQs-ZADC

The rename was preceded by the safety read, not followed by an
apology:

- **The seal's byte-compatibility law was traced in code before
  a byte moved.** `read_settings_file` (src/settings/
  settings_codec.rs) carries the path-security read and the size
  cap — NO template check; the seal's verification recomputes the
  hash over the file's own bytes above the seal line. A standing
  sealed config therefore keeps loading byte-compatible through
  the rename; the new header text lands only on the next save —
  the legal re-seal lane (the ONE writer's own path). The
  `[zxq]` grammar is FROZEN and untouched.
- **The sweep classified every occurrence first.** 141 name
  occurrences and 4 full-form occurrences across the LIVE tree
  (src comments, the two sealed-file header strings, the
  window's engine label and its test pin — changed in lockstep,
  one commit — the proof scripts' comments, README, and the live
  doc surfaces: ENGINE, GLOSSARY, FAQ, CREDIBILITY row 7,
  FIELD_RECORD, NOTES, the docs index's live line). The dated
  records (CHANGELOG's dated sections, the audit records,
  INNOVATIONS' dated sections, the docs index's dated lines)
  keep the oxyzenQ-77ADC spelling — the estate's own history
  law (the d7ed309 precedent: history is not renamed).
- **The one-name statements carry the rename.** ENGINE.md's head
  and the settings store's name law now read oQs-ZADC —
  **Z**enlysium **A**daptive **D**ynamic **C**uriosity — with
  the rebrand's date and lineage named (from oxyzenQ-77ADC, the
  night-cybergym-8 name that had unified ZXQ-77 and ZXQ-O2).
- **The verification sweep**: zero oxyzenQ-77ADC remaining
  outside dated records; zero stale bare full-form in live
  files; the label/pin pair matching byte-for-byte; the palette
  gate's own logic run locally over the whole tree — clean.
  Strings-and-comments only: no behavior change, the A/B
  benchmark honestly skipped. The sandbox carries no Rust
  toolchain (stated, not hidden), so CI is the compile-and-test
  proof — the final window below is that proof's carrier.

## 3. The bot identity — oQs-BW1

The sweep read the whole tree before renaming: **AXP1** lives
only inside a dated zylaxion audit's own prose (the mirror
machinery that stayed unported — sealed history, kept), and
**gitbot** appears nowhere in the tree. The ONE live bot
identity was the maintenance lane's `zenictra-deps-bot` — the
weekly lock-refresh lane's commit identity. Both lines now
read oQs-BW1 (the `git config user.name` and the commit
message's `Signed-off-by`), with a comment naming the full form
(oxyzenQ-systems Bot Work 1) and the rename's date; the landed
deps commit (`4d4bc0c`) keeps its historical author — history
is not renamed. YAML-only: no schedule, no permissions, no
trigger touched, and the workflow's comment style kept (no new
yamllint findings). The lane's next Sunday run is the live
proof.

## 4. The fleet

Three landing pushes rode the night back-to-back (the
correction, the rebrand, the bot), and the pushes superseded
each other's windows mid-flight — the concurrency groups
cancel a ref's in-progress runs when the next push lands, so
the correction's and rebrand's windows read mostly CANCELLED,
never failed (52dabb8: 28 cancelled, 1 green; 9cc5e08: still
draining when superseded). The verdict lane is therefore the
FINAL push of the night — the docs-sync push this record rides
— whose window runs the whole battery on the bytes that carry
all three changes. That window is watched to its last row; its
readings land in the ledger's evening table as they complete.
A cancelled lane is an unread lane: this night does not call a
window green it did not read whole.

The final window answered whole (`fe3d9c4`, read 18:56): FIFTY
check-runs, every one SUCCESS — zero failures, zero
cancellations, the conclusion distribution read from the API
itself, never assumed (the superseded windows' lanes were
cancelled in flight, never failed; their bytes are this window's
own). The whole battery — CI, the tap build, every E2E seat,
Kani, Miri, the proof battery, CodeQL, arm64, the fuzz lanes,
the reproducible chain, the security audit, the gate lanes, the
Supermassive host lane — green on the bytes that carry all four
of the night's commits: the correction, the oQs-ZADC rebrand,
the oQs-BW1 bot, and the night's record. This is the
compile-and-test proof the sandbox could not run (no Rust
toolchain locally, stated), and the first all-green window
since the previous day's 14:16 UTC row. The CI watch is closed:
all passed, all green.

The watch's own last row (`8b57a7c`, the all-green recording's
docs-only push, read 19:10, IDENTICAL product bytes) read the
wave back two seats wide — 7.4's write at 61 µs against the pin
23 (band 11..35, max 148) and 6.6's at 50 µs against 28 (band
16..40, max 131), every witness source calm (steal 0.00%, wait
share 0.00/0.01, PSI 0.40/0.47%) — the class the ledger has read
all evening, on bytes the all-green window itself proved: the
environment's wave, not a change's. Forty-eight of fifty lanes
green, zero cancelled; no band moved, no re-sample; the row
lands in the ledger's evening table and the watch closes
there — the product's verdict stands on the all-green window
before it.

## 5. Findings reported, not silently fixed

- The docs index's dated-records list (docs/README.md) stops at
  2026-12-28: the 2026-12-29 audit records (the cafe rounds
  three through nine) carry no index lines — a pre-existing
  gap this night did not widen (tonight's entry is indexed;
  the gap is the estate's to backfill as its own task, one
  line per record by the section's own law).

## 6. The version bump's mid-bump death — fixed, proven, recoverable

The owner's report, pasted verbatim from the real machine: a
future-mitigation rehearsal (`./scripts/dev/version-to.sh
v80.0.0-alpha.1`) died mid-bump with
`line 337: /usr/bin/awk: Argument list too long` — the tree left
half-versioned at seven modified files. The cause, measured: the
changelog carry passed the whole `[Unreleased]` body (the
cycle's running prose) to awk through an ENVIRONMENT variable,
and the kernel caps a single environment string at 128 KiB
(MAX_ARG_STRLEN; E2BIG at the exec). The [Unreleased] section
had grown past it — 225,632 bytes this night — so the exec
died. Not premature: the first cycle whose ledger crossed the
cap.

The fix is the transport, nothing else: the heading and body
now ride through temp files read by getline (byte-literal —
the same escape-safety that kept the lane off `awk -v`), the
splice program's 58 logic lines unchanged. Proven, not claimed:

- A/B on a small body: the old and new transports produce
  byte-identical ledgers.
- The old transport reproduced the owner's death exactly — the
  same error line, exit 126, the same seven-file half-bumped
  tree (end-to-end in a throwaway clone with the machine's cargo
  shape emulated: offline blocked, online pass moving the lock
  version lines).
- The recovery, proven on that exact half-bumped clone: a plain
  re-run of the same command heals through the script's own
  already-at branch — locks re-verified, "detail carried", exit 0
  — and a further re-run is a quiet no-op with the changelog
  byte-untouched. A fresh clean landing and the recovery path
  land byte-identical ledgers.
- The repo's own batteries on the fixed script: the changelog
  carry battery 24 passed, 0 failed (F1-F10, including the
  byte-verbatim carry and the idempotence pin); the sibling
  scan battery 11 passed, 0 failed.

The one thing this sandbox could not run is a real cargo — the
lock lanes ran emulated, and the owner's real machine is the
final seat for those (their locks had already verified past the
death point).

The first push of the fix (`7e0a32d`) was itself caught by the
estate's gates a second time this night: the Gate-keepers
wholesale lane went red on **codespell** — the fix's own
variable name `h t m p` (spaced here to stay off the dictionary)
read as a misspelling of "html" (seven occurrences; the gate's
exit 65 named only the tool, the log
named the lines). The variables are now `heading_file` /
`body_file` (and the awk paths `heading_path` / `body_path`) —
descriptive, dictionary-clean, verified locally with codespell
2.4.3 under the repo's own `.codespellrc` before the push, and
the whole chain re-proven with the renamed script (the pre-fix
death, the recovery, the batteries 24+0 and 11+0). The same
window read the environment's own reds beside it: the chaos
root lane's deliver slice at -9 µs against the pin 22 (band
-8..52) with the load NAMED by its own witness (the tracer's
perturbation 783 µs over its 600 µs cap — the seat's scheduling
as the tracer itself felt it), and the E2E's 6.12-rt and 7.4
seats on the evening's usual write row — the product bytes
identical to the all-green window's, the classes the ledgers
already carry.

The fix's final window (`151e384`, read 20:17, every seat's
annotations read to the last row) closed the story: the
Gate-keepers wholesale lane GREEN (the codespell fix proven by
the fleet a third time this night), the chaos root lane green,
the whole product battery green — and the environment's wave
three seats wide (6.8 at 42 µs against 23, band 13..33; 6.6 at
63 µs against 28, band 16..40; 7.4 at 47 µs against 23, band
11..35 — all write-row, every witness source calm), the
night's widest wave on bytes whose product half is the
all-green window's own. No band moved, no re-sample; the
ledger's evening table carries the row. The version bump's
mitigation is proven whole: the carry rides files, the recovery
is a plain re-run, and the owner's half-bumped tree heals the
moment the fix is pulled.
