<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cybermaster-7 — the audit record (2026-12-31)

The owner's asks, as the night received them: (1) the fresh setup
uses the keys `a`, `b`, `c`, not the arrows; (2) the version bump
takes the zyntralium shape — simple, it writes the bumped version
under the release section and moves no changelog message; (3) the
cargo build alias is not in step with zyntralium: `zenictra -V`
reported `Build: local-linux-amd64-musl` where `zyntralium -V`
reports `Build: local-pro-linux-amd64-v3-musl`. Standing law for
every ask: prove it works for real, not as a gimmick; the commit
tool-chain is probed first and nothing lands on `main` carrying the
harness vendor's attribution line. Every claim below names what it
was checked against.

## 0. The session, the tool-chain, and the trailer gate re-proven

The sandbox was fresh: no clone, no Rust, no root. The clone is the
owner's `main` (`0f979ab` at the start), the identity is the
owner's, `commit.gpgsign` is unset, and the fine-grained credential
lives in `~/.secret` (mode 600, outside the tree), read at use time
by a repository-local `credential.helper` — never in a remote URL,
never in a tracked file, never printed. The toolchain the build
needs came from the repository's own `bootstrap-ebpf.sh` (stable
1.101.0, the dated eBPF nightly, bpf-linker 0.11.1 verified against
the pinned sha256, b3sum 1.8.7); the one host gap was the `zstandard`
extractor module, installed before the second run.

**The tool-chain probe, as the owner asked for it.** The sandbox's
git is the stock binary: the global config carries an identity
alone — no `core.hooksPath`, no `commit.template`, no signing key,
and every template hook is an inactive `.sample`. So the only way
the vendor line could reach `main` is the commit message itself,
and the repository's own gate is the wall. Three runs in a
throwaway clone, read as raw bytes:

- CONTROL — hooks NOT wired, a message carrying
  `Co-Authored-By: Z CLI <noreply@z.ai>`: the commit FORMED (exit
  0, the vendor line in HEAD). The wiring is what makes the gate.
- NEGATIVE — `core.hooksPath=.githooks`, the same message: REFUSED
  (exit 1, "a tool vendor's attribution trailer rides this
  message"), HEAD unchanged.
- POSITIVE — wired, the owner's shape: the commit landed, and the
  trailer block read through `git interpret-trailers --parse` is
  exactly the owner's two lines.

The gate's own fixture matrix: 10 passed, 0 failed. Every commit of
this night then went through one helper that runs the gate on the
message BEFORE staging, re-reads the trailer block independently,
and compares the STORED message (`git cat-file commit`) byte for
byte with the written one before any push; a push is accepted only
when `git ls-remote origin refs/heads/main` equals local HEAD.

## 1. The build label — the alias knows its tier and now says it

Root cause, read in the code: `src/info/build.rs` documents the
`local-pro-<shape>` label as "a local alias build (the alias stamps
ZENICTRA_BUILD itself)", and `build.rs` forwards the stamp — but
neither alias in `.cargo/config.toml` stamped it, and the header
comment still claimed zenictra "carries no compile-time
build-label subsystem (no Build: line in -V)". An alias build
therefore compiled the v3 tier and then reported the plain-build
fallback, which names no tier.

The fix: both aliases carry
`--config env.ZENICTRA_BUILD="local-pro-<alias name>"` (the
zyntralium spelling), the stale paragraph is replaced with the
truth, and `scripts/gates/check-release-parity.sh` — which already
parses the alias with `tomllib` — now holds the stamp beside the
`-C` token contract. Proof on this host, through the alias itself:

```
$ cargo pro-linux-amd64-v3-musl
$ target/x86_64-unknown-linux-musl/pro-linux-amd64-v3-musl/zenictra -V | grep Build
Build: local-pro-linux-amd64-v3-musl (0f979ab-dirty)
```

The same binary: no INTERP program header, no DT_NEEDED entries
(`ldd`: statically linked), and v3-class instructions present in
its text — the label now names what the binary is. The gate is not
a gimmick: with the stamp removed, misspelled, or doubled, each run
refuses with the law named; restored, it passes.

Left as it was, on purpose: the aliases still omit `-D warnings`
and `+crt-static`. The first is the documented local-build posture
(a local build has no business failing on warnings; the release
lane adds the token); the second is the musl target's own default,
which the release lane VERIFIES (no INTERP, `ldd`'s refusal) rather
than assumes. Adding either would change the `-C` token set the
parity gate compares against the release matrix.

## 2. The fresh-install pad — a, b, c

`Config::default_config()` plants three pointer bubbles keyed `a`,
`b`, `c` (each the touch at its center, the default a character key
carries) on a horizontal row of the 1920x1200 base canvas, 110 px
apart. The arrow-keyed square of night-cybergym-3 is no longer the
default. The arrow lane is untouched: an arrow bubble is one edit
mode retarget or one `inject` line away, and every arrow is free on
the fresh pad.

The one law that needed care: an install that already carries the
arrow square (pristine under the previous default) is NOT rewritten.
It loads, it validates, and it is no longer pristine — so the
adaptive canvas never re-spaces it and nothing converts it behind
the owner's back. A test pins exactly that, plus the fresh
`a -> up arrow` retarget and the retired square's file form parsing
back whole. The config, keys and settings modules: 97 passed, 0
failed (95 before the night; two added, one re-cut to an explicit
fixture since it had assumed the pad owned the arrows).

Docs sync: the README (three passages), FAQ (two), INNOVATIONS (two
drill records), and six source comments described the default as
arrow-keyed — two of the README/FAQ passages were stale twice over
and still said W/A/S/D. All name the a/b/c row now. The welcome
animation's budget comment follows the three-bubble estate
(1885 ms, still under the idle window it must beat).
`assets/zenictra.toml.example` keeps its arrow showcase: it is the
feature's example, not the default, and its own test still holds.

## 3. The bump — the zyntralium shape, nothing carried

What was wrong: `scripts/dev/version-to.sh` wrote the ledger line
and then CARRIED the whole `[Unreleased]` body into a dated, titled
`## [vX.Y.Z]` section — about 250 lines of awk with an anchor
healer and a `--tagline` option. The owner's word: simple; write
the version under the release section; move nothing.

What it is now (the reference's `ledger_preflight`, ported and
read against this tree's changelog, which carries the owner's
release-detail sections below the version lines):

- The ledger BLOCK is the `## [Released]` heading down to the next
  `## ` heading; inside it only blank lines and bare version lines.
  The detail sections below are the owner's record: never read,
  never rewritten.
- Law 1, shape: exactly one Released and one Unreleased heading,
  Released first (a pure block sitting below relocates above,
  loudly); foreign content inside the block refuses; the blank
  spacer under the heading must be present.
- Law 2, semver: the bump must be a step up from the ledger's top
  by SemVer 2.0.0 precedence (`ver_lt`: a pre-release promotes to
  its own release; `1.0.0-rc.2` sorts before `1.0.0-rc.10`); a
  downgrade refuses unless `--force` records the deliberate reset.
- Law 3, the verified splice: the line must sit inside the block
  exactly once afterwards with Released above Unreleased; any other
  outcome restores the file and fails the run.
- Law 4: the release's git history, printed while it is made.
- The whole pre-flight runs BEFORE any manifest moves. The write is
  the version line alone. `--tagline` is gone; `--force` is new.

The six functions the bump keeps outside the changelog lane
(current version, sibling scan, validation, the two lock syncs)
are byte-identical to the previous script — checked function by
function against `HEAD`.

Proof. The battery is re-cut on the new law, the functions
extracted from the shipped script at run time: 52 checks over
thirteen fixtures, 52 passed. On the real ledger a bump adds
exactly one line and removes none. Mutation runs: the semver gate
removed — the downgrade fixture goes red; `ver_lt` replaced by GNU
`sort -V` (the comparator bug the reference once carried) — the
real-ledger fixture goes red; a fault-injected splice that writes
the version twice — refused with exit 1 and the file restored
byte-identical. The sibling-scan battery: 11 passed.

One finding about the reference, reported here and NOT acted on
(zyntralium is outside this task's tree): its
`ledger_relocate_released_block` filters the block with a pattern
that keeps blank lines, so the blank spacer under the heading reads
as "foreign content" and the relocation heal refuses every real
ledger. This port filters blank lines as part of the pure shape
and proves the relocation on a fixture with spacers.

## 4. The CI waves

The night's commits were pushed one at a time; the fleet's own
concurrency rule cancelled the earlier pushes' runs in favour of the
head. Two reds surfaced and both were the pad change meeting a proof
that still named the old default:

- `d3cacb7`: the arm64 proof lane — Row A of the pristine-pad
  battery read the planted file as a failure because its law was
  the arrow square. `fa54f6e` made the battery read the a/b/c row
  (its reader is checked against the file `config-setup-new`
  really plants; the 1280x720 spacing it expects is the exact one
  the red run printed).
- `fa54f6e`: both proof lanes — Row B read 1296 px "at the base
  canvas's place" against a 250 px ceiling, with the pad correctly
  spaced: the a/b/c row's base place runs to x = 388, and on the
  1280x720 seat the centered oQs-control window starts painting
  inside that (the arrow square's base place had ended at x = 342,
  clear of the window by 2 px). `33c068a` reads the base place left
  of the central window lane — where the pad's own base bubbles a
  and b stand whole, so a misplaced pad still reads a whole bubble —
  and refuses by name a seat that cannot tell the two apart.

On `33c068a`: the Gate-keepers, Fuzz, Resource Contract, Security
Audit, Reproducible Release Chain, CI, Cross-Arch Parity (arm64),
Proof, CodeQL, Supermassive and Kani lanes green; the remaining two
lanes' verdicts are recorded in the night-oQs-1 audit record, which
followed this one on the same head line.

## 5. What was left at its peak

- The `.gitignore` secrets law: all nine required patterns present.
- The actions pins: all pinned to full commit SHAs; the freshness
  sweep reported honest skips while rate-limited, nothing blocked.
- `check-all -q` under its two-minute cap: exit 0, no FAIL line.
- `gate-keepers.sh`: all seventeen sections green on the final tree
  (batteries 52 and 11).

## 6. The night's commits

1. `12fb34a` — the aliases stamp their `local-pro` build label; the
   release-parity gate holds the stamp.
2. `52fe082` — the fresh-install pad is the a/b/c pointer row; the
   arrow square an install carries is kept whole.
3. `d3cacb7` — the bump writes the version line under Released and
   carries nothing: the zyntralium pre-flight replaces the carry.
4. `fa54f6e` — the pristine-pad proof reads the a/b/c row (the arm64
   proof lane's red); no comment calls the arrow pad the default.
5. `33c068a` — the pristine-pad proof reads the base place left of
   the window lane (both proof lanes' red).
6. This record, its index row, and the changelog's running entry.

## 7. The second wave — the re-read prompt: the fourth key, the once-printed refusal

The prompt arrived again the same night. Read against what had
landed (section 0's law: a re-read is audited, never redone), the
deltas were two: ask (1) now names FOUR keys — `a`, `b`, `c`, `d`,
where wave 1 received three — and a new ask rides it: `zenictra
config-setup-new` on a healthy file printed its refusal TWICE, the
first copy white, the second red.

**The fourth key (`ad03043`).** The row's fourth bubble is a
pointer bubble keyed `d` at the 110 px pitch, base x 450 — four of
the 50-key domain spent on purpose, 22 letters free. Everything the
three-key row had re-derived: the welcome budget (the stagger is
`25*4`; the total lands at 1910 ms, still under the ~2.6 s idle
window its comment must name), the pristine-pad battery's math
(the base place runs to x = 498; on the 1280x720 CI seat the
window lane still clips the stray box at 320 and the base bubbles
a and b stand whole left of it — the precondition holds as
before), the reach at the 640x480 floor (d spaces to 150, 224;
whole at the 64 px size cap), and the docs (README's three
passages, FAQ's two, INNOVATIONS, the keys/config/on/rebind
comments — and the letters' own arithmetic: 23 free letters became
22). The retired arrow square's survival law needed nothing: it
was already not pristine since the row landed.

**The once-printed refusal (`f938f51`).** Root cause, read in the
code: `plant_fresh`'s refusal arm did `eprintln!("error:
{refusal}")` AND returned the refusal as `SettingsError::Validate`
— the verb (`config_setup::run`) then printed it again through
`output::error`, the styled red lane. The inner print was the white
first copy the owner saw. The fix is the shape the labeled-lane
law already taught: the Err IS the report; nothing prints inside
a Result, the caller owns the print — one home per fact. The
planting warnings (`! {e} — planting the fresh estate`) stay: they
are progress notes on the Ok paths, printed once, and the
overlay-spike lane's own (that bin compiles this file without an
output module).

**The depth audit the ask demanded.** Every stderr lane, end to
end: the nine `eprintln!` sites (the config collision warning, the
stale-slot notice, the loader's diagnostic interface, the spike's
own exit, the player's `fail!` retry lane, the two planting
warnings, the one duplicate — fixed) and every `output::error` /
`output::warning` call site (the verbs, main's update lane, the
UX bridge — each prints at its own point of failure and returns an
exit code; no callee of these prints first; the update lane is
silent inside). Verdict: exactly ONE print-plus-propagate
duplicate existed, and this wave closed it.

**Proven on this host**, through the full toolchain
(bootstrap-ebpf.sh; the zstandard extractor gap closed by the
module install): `cargo test` 554 passed, 0 failed; `cargo fmt
--check` and clippy clean; the 600-line law holds (the widest
touched file at 597). Through the musl alias build (the working
tree at `d503f1c` carrying this wave's two changes, the label
reading `d503f1c-dirty`):
`Build: local-pro-linux-amd64-v3-musl`, statically
linked — and the two binary runs: a fresh plant writes the sealed
file with `a`, `b`, `c`, `d` at the base places, hash-verified on
the disk; the second `config-setup-new` on that healthy file
refuses with EXACTLY ONE stderr line, exit 1 — the pty transcript
carries the bold-red label bytes (`ESC[1;38;2;255;90;90m error:`
`ESC[0m` `ESC[38;2;255;90;90m ...`), the same red the second line
always had, now the only line. The sandbox's own `NO_COLOR=1` and
`TERM=dumb` had to be unset for the color proof — the gate's
refusal there is its own law working.

**The trailer gate, re-proven this wave** (the standing ask): a
throwaway clone, three runs — hooks unwired, the vendor trailer
commits (control proves the wiring is the gate); wired, the same
message is refused with HEAD unchanged; wired, the owner's shape
lands, its trailer block read back byte for byte. The fixture
matrix: 10 passed. The bump batteries re-run on the final tree:
52 and 11 passed.

## 8. The second wave's commits

1. `f938f51` — the healthy-file refusal prints once; the depth
   audit's verdict recorded.
2. `ad03043` — the fresh pad spends the fourth key (a/b/c/d); the
   battery's math re-derived, the docs synced.
3. This record's second wave, its index row, and the changelog's
   running entry.
