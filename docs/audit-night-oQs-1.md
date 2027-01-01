<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-oQs-1 — the audit record (2026-12-31)

The owner's ask: a depth audit of all infrastructure and of the
sharpest skill — is each precise and real, or a gimmick; security
above bank and enterprise grade; prove it works; skip what is
already at its peak and do not over-engineer. Standing law: every
commit in the owner's shape, nothing on `main` carrying the harness
vendor's line (the probe and its three runs are recorded in
audit-night-cybermaster-7.md, section 0 — the same session, the same
clone, the same helper).

## 0. How the audit was run

The tree is heavy (501 files; about 33k lines of Rust under `src/`
and `ebpf/`, about 22k under `test/` and `fuzz/`), so the reading
was split into three independent sweeps, each read-only and each
required to name file, line, evidence, and whether a claim was
CONFIRMED by running something or INFERRED by reading:

1. infrastructure — `scripts/`, the hooks, the nineteen workflows,
   `build.rs`, the pins, the installer pair;
2. the trust boundaries — the config plane and its seal, the
   `unsafe` sites, the panic sites, the parser under adversarial
   input, the atomic write, the uinput device, the environment, the
   update probe, the signature ladder;
3. stability, hygiene and the hot paths of the player and the scene.

Nothing was changed on an auditor's word alone: every finding that
led to a commit was re-read at its call site first, and every fix
was proven — by a mutation the gate must catch, by a fixture, or by
the real binary. The findings are grouped below as CLOSED (with the
proof), REPORTED (real, left for the owner's word, with the reason),
and AT PEAK (checked, nothing to do).

## 1. Closed — the CI lanes' trust (commit `e953bed`)

- `crates-io.yml` expanded `${{ github.ref_name }}` straight into
  the bash source of the one job holding the publish token: a
  crafted tag name would run as code before the strict-semver line
  judged it. The tag now rides the step's `env`, the shape
  `release.yml` already carried. A sweep of every workflow finds no
  other expression inside a `run:` block.
- `gate-keepers.yml` downloaded the actionlint archive and installed
  it as root with no checksum. The v1.7.7 linux_amd64 asset's
  sha256 was computed from the download itself and is checked before
  `tar` and `sudo install`.
- The committed `ebpf-prebuilt/zenictra-tap.o` — the kernel-side
  payload every registry install embeds — was only ever matched
  against the pins its own writer recorded. The eBPF job of
  `ci.yml` now compares the object it builds from the tree with the
  committed bytes. On this host the two are identical
  (`8bbf5d56...`, 2488 bytes).
- The CLA/DCO gate accepted any well-shaped `Signed-off-by` line. It
  now requires the commit's own author (name and email as the API
  reports them), refuses a third-party sign-off and a commit with no
  author identity, and its workflow checks out the DEFAULT BRANCH so
  a pull request cannot edit the gate that judges it. The fixture
  matrix grew from 11 to 14 cases and rides gate-keepers section 14.

## 2. Closed — three gates that could not fail (commit `2697e3f`)

- `check-actions-pins.sh` only ever SAW sha-shaped pins (its regex
  demands forty hex digits), so a workflow with one real pin and any
  number of moving tags reported `pins=1` and passed. The pin-shape
  law refuses, in every mode and before any network verdict, every
  `uses:` that is neither a full commit SHA, a local action, nor the
  one documented exception (`github/codeql-action` on a major tag,
  named in `codeql.yml`). Mutation: `@v4` on one line refuses; a
  docker image by tag refuses; the tree passes.
- `check-evidence-hashes.sh` printed the literal `7/7` for every
  lane (the manifests carry eight rows) and verified only the rows a
  manifest held. Counts are read from the manifests, the three lanes
  must mirror one path set, and that set must equal the tracked
  evidence files. Mutation: a row deleted from all three manifests
  fails, naming `timeline.md`.
- `check-version-parity.sh` sourced extracted text from
  `/tmp/<name>.$$`; the text now lands in a `mktemp` file.

## 3. Closed — the config plane's residuals (commit `fb13622`)

Each proven on the real binary or pinned by a test:

- a relative `HOME` planted the config under the working directory
  (the XDG redirect has refused the same shape by name since
  night-cybermaster-6). Now: `error: HOME="relative-home" is
  relative ...`, exit 1, nothing planted. A `HOME` or
  `XDG_CONFIG_HOME` whose bytes are not UTF-8 is refused by name
  too (the old lane read it as unset and fell back to `~/.config`).
- the update probe's `curl` inherited `~/.curlrc`, so a user config
  with `insecure` turned off the TLS verification the verdict rests
  on; it now runs with `--disable` first, `--proto =https`, and a
  1 MiB ceiling on the answer.
- a sealed session layout with a negative place read as healthy; the
  parser now applies the coordinate law every bubble follows.
- the update cooldown stamp was written through a plain `fs::write`
  at a predictable `/tmp` path and followed a planted symlink; it is
  written to a fresh file renamed into place, and a test plants the
  symlink and reads the target untouched.
- `click_center` overflowed on a legal `i32::MAX` coordinate in a
  debug build; the sum saturates.

## 4. Closed — the player's exit and echo paths (commits `ffe20bd`, `bf5e5b5`)

- `on` opened the gate and then the dropped-events ledger; a ledger
  failure returned with the gate open and the pid slot filled — the
  one exit path that skipped the cleanup lane. The ledger opens
  before the gate now.
- The echo ruler saturated: `monotonic_ms()` clamped at `u32::MAX`
  once CLOCK_MONOTONIC passed 49.7 days, so no injected arrow
  matched its echo window and the re-injection loop the echo law
  prevents returned on every long-lived machine. The ruler wraps
  like the kernel's own millisecond stamps, which the wrap-aware
  comparator already expected; a test pins the wrap.
- An arrow press whose echo arm failed was injected anyway; the arm
  fails closed and the press is skipped. A release is never skipped
  (a held arrow is the worse fault; the echo of a release changes no
  state).
- The player's stdout ran on raw `println!` while the gate was open:
  a dead reader (`zenictra on | head`) panicked, the panic unwound
  through the loop, and the cleanup never ran — the gate left open,
  the pid stale, the config left 0444. Every open-gate stdout write
  rides the broken-pipe-safe writer; the new gate
  `check-stdout-print.sh` holds the law (a planted raw `println!`
  is named; the lines before the gate opens are left alone on
  purpose) and rides gate-keepers section 15.

## 5. Reported — real, left for the owner's word

Each was confirmed by reading; none was changed, because each is a
design decision or a lane this sandbox cannot exercise end to end.

1. The release artifact is not byte-reproducible as published:
   `release.yml` never sets `SOURCE_DATE_EPOCH` (only
   `repro-build.sh` does), so the published binary stamps the wall
   clock while a rebuild stamps the commit time, and
   `reproducible.yml` compares host to host, never the release
   asset. The smallest fix is two env lines in the release build
   step (`SOURCE_DATE_EPOCH=$(git log -1 --format=%ct)`,
   `CARGO_INCREMENTAL=0`) and a `cmp` against the repro artifact on
   tag pushes; it touches the release pipeline, so it waits.
2. The weekly dependency lane (`maintenance.yml`,
   `ship-dependency-lane.sh`) opens a `cargo update` pull request
   that auto-merges with no human review; cargo-audit and cargo-deny
   cannot see a day-zero poisoned release.
3. The tap is system-wide but handed to one account
   (`loader_handover.rs`): on a multi-user host the recipient can
   record other users' keystrokes. A stated boundary, or a seat- or
   session-bound tap.
4. Hot path, INFERRED (no profiler in the sandbox): while a key is
   held the scene repaints the whole canvas every frame
   (`region_live.rs`: a 9 MB memset at 1920x1200, 33 MB at 4K, plus
   a full-surface upload) and re-runs the per-pixel distance field
   per bubble; with the window open the whole layout is rebuilt per
   pointer event; the replay lane's Wayland roundtrip has no
   timeout; a poll error retries forever at 10 ms. The real fix is
   damage tracking (the press-motion boxes alone), which needs the
   single-slot release-synced drawing first.
5. The `zenictra-attach` and `zenictra-handover` systemd units run
   as full root with no `ProtectSystem`, `ProtectHome`,
   `PrivateTmp`, `NoNewPrivileges` or `CapabilityBoundingSet`.
6. Verdict lanes ride floating tools: cargo-deny and cargo-fuzz
   install unpinned; the fuzz and miri lanes use the moving
   `nightly` (one comment calls it "the pinned toolchain").
7. Smaller, by file: `check-commit-gate.sh` reads the staged modes
   from the work tree, not the index (gate-keepers section 2 still
   catches the staged case); `release.yml` treats a `workflow_dispatch`
   on an existing tag like a push (re-uploads, un-drafts);
   `uninstall.sh` runs `sudo zenictra detach` off `command -v`
   (sudo's `secure_path` is the only wall); the atomic write
   discards the file fsync's result and never fsyncs the directory
   after the rename; a CRLF copy of a sealed file fails the seal; a
   session name may carry terminal control bytes; the ring record's
   alignment is a `debug_assert` only; uinput short writes are not
   detected.
8. Stale claims, by file: `ebpf/rust-toolchain.toml` says "1.98.1
   stable" beside a `1.101.0` pin; `update-deps.sh` says "NO prebuilt
   lane"; `.githooks/*` carry a non-canonical copyright line. The
   DNS hardening exists as an action but eleven workflows inline
   their own copy; the release platform list lives in three places.
9. About the reference, not this tree: zyntralium's
   `ledger_relocate_released_block` filters the Released block with
   a pattern that keeps blank lines, so the spacer under the heading
   reads as foreign content and the relocation heal refuses every
   real ledger (recorded in audit-night-cybermaster-7.md, section 3).

## 6. At peak — checked, nothing to do

- Every `unsafe` site enforces its invariant at the call site (fd
  checked before `OwnedFd::from_raw_fd`, buffer lengths exact,
  checked mmap, async-signal-safe write alone in the handler); the
  one exception is the ring alignment of item 7.
- No panic site is reachable from untrusted input in the shipped
  build; the one debug-only overflow is closed in section 3.
- The config parser refuses every adversarial shape it was given —
  NUL bytes, invalid UTF-8, a 10 MB line (the 128 KiB cap), 3000
  bubbles, a 51st bubble, duplicate keys, negative and overflowing
  coordinates, floats, `key = ""`, a missing or bare or wrong seal —
  each with its line and reason.
- The seal is a plain SHA-256 (anyone who can write the file can
  reseal it); the real guard is the read fence — one `open` with
  `O_NONBLOCK`, the opened handle judged (regular file, owned by the
  running user, not group- or world-writable), then read through the
  same handle: no stat-then-read window. A FIFO is refused without
  hanging; a planted temp symlink is not written through.
- The uinput devices carry fixed names and IDs; every setup ioctl
  result is checked; no fd leaks on the error paths.
- The signature ladder fails closed on every degraded state; the
  loader proceeds only on `Pass`.
- Action pins: 63 of 66 remote `uses:` are full SHA pins, the three
  moving tags are the documented CodeQL exception (now held by the
  pin-shape law). No `pull_request_target`, no deprecated syntax,
  permissions declared in all nineteen workflows, secrets never
  echoed. Every committed download pin (bpf-linker, b3sum, ydotool,
  the e2e kernel packages) matches the upstream asset's hash.
- The installer pair: every root-invoked path is a constant, nothing
  downloaded runs as root, the udev rule loosens nothing.
- No dead code hides behind an allow; no unbounded growth in a
  multi-hour `on` (every buffer is bounded, pruned, or capped); no
  lock-poisoning cascade; the fd-recycling fix holds.

## 7. The CI waves

The night's commits were pushed one at a time behind the
cybermaster-7 commits; the fleet's concurrency rule cancelled the
earlier heads' runs in favour of the latest. Two reds surfaced and
both closed: the Gate-keepers lane's lint quad refused the word
`third party` in a fixture name (`952643f`), and the LOC gate caught
two test files this night pushed over the 600-line cap (`3d71051`).
On the head `0bfe106` every one of the thirteen lanes is green.
One lane needed a second attempt and the record keeps both numbers:
the Supermassive E2E's 7.4 witness leg first read a witness tax of
8 us against the pin 0 us (band -6..6) — two microseconds past the
band, on a tap object that is byte-identical to the committed one
and an `ebpf/` tree this night never touched. The failed jobs were
re-run on the SAME commit through the API and the same row read
0 us against the pin 0 us: a runner reading, not a regression.

## 8. The night's commits

1. `e953bed` — the CI lanes' trust fixes.
2. `2697e3f` — three gates made able to fail.
3. `fb13622` — the config plane's residual closes.
4. `ffe20bd` — the player's exit and echo paths.
5. `bf5e5b5` — the stdout writer law and its gate.
6. `952643f` — the DCO fixtures' names satisfy codespell.
7. `3d71051` — the two added tests moved back under the LOC cap.
8. `7db3e19` — this record, its index row, and the changelog's
   running entry.
9. `0bfe106` — the record's spelling satisfies codespell.
10. This closing edit: the final head's CI verdict, both E2E
    readings kept.

## 9. Second pass (2027-01-01) — the re-sent prompt, audited rather than redone

The owner re-sent the night-oQs-1 brief on the year's first day. The
standing rule for a re-sent prompt: audit what landed, never redo it.
The first pass's commits stand in history (`e953bed`..`0bfe106`), the
tree is green across its lanes on the night-engrave-1 head, and every
item of section 5 was re-read and found unchanged - still the owner's
word (the release's `SOURCE_DATE_EPOCH`, the auto-merging dependency
lane, the single-account tap handover, the inferred hot path, the
units' hardening, the floating verdict tools, the by-file items). What
follows is only what this pass found beyond the first.

### 9.1 Closed — the one root-privileged writer was unfenced (`2681f21`)

The first pass fenced the config plane's read and the cooldown stamp's
write and recorded, at section 6, that "a planted temp symlink is not
written through". It did not walk the attestation log. `attach` runs
as root and the log's append was the tree's one ROOT-privileged write
at a fixed path, opened bare: `create_dir_all` for the home (the
umask's mode), a plain append open that follows a symlink planted at
the path (CWE-59), a default-mode file. The fence now mirrors the
config plane's idiom - the home created 0755 and judged whenever it
stands (a real directory, never a link; owned by the effective user;
writable by no one else), `O_NOFOLLOW` and `O_CLOEXEC` on the open
(a planted link refuses with `ELOOP`, its target never written
through), the handle's own inode judged (regular, owned, no group or
world write), a new log set to the readers' 0644 by law rather than
the umask's answer - and every refusal stays fail-open. Four pins on a
real filesystem hold it: the planted symlink (ELOOP, the target
byte-identical), the world-writable home, the linked home, the new
log's mode. Miri's shim was read at its source: it honors
`O_NOFOLLOW`; the log tests are the native lane's own either way.

### 9.2 Closed — latent pins made honest (with night-engrave-1; `7b156a8`)

Three pins that could not fail, found in the neighborhood of the
owner's window revision and closed there or here:

- The height band's floor had drifted from its own arithmetic since
  the fifth footer row - 300 promised a two-row viewport and delivered
  twenty pixels, and nothing read the viewport's height. Recomputed
  for the two-row footer at night-engrave-1 (238) and pinned here: at
  the floor the viewport stands at least 51 px, so a footer that grows
  without the floor following reds by name.
- The window paint's gap-band pin had bounded an EMPTY range since
  its first cut (its footer top was the viewport's own formula). It
  reads its fourteen real pixels now.
- Two file-level stale claims from section 5's item 8 corrected in
  place: the eBPF toolchain comment named a retired stable pin, and
  the dependency script's header said the tree had NO prebuilt lane.

### 9.3 Closed — the retired law swept from the source (`4541bef`)

Nine comments in the scene still described the footer's retired law
in the present tense after the exit verbs moved into the sub-box.
Each names the standing law; the owner's historical quotes stay
quotes.

### 9.4 Reported — new, the owner's word

- The dependency lane and the prebuilt pin: `update-deps.sh` refreshes
  every manifest's lock, `ebpf/Cargo.lock` included, but never rewrites
  the prebuilt manifest whose tree pin covers that lock. A refresh that
  moves it therefore reds the lane's parity gate by name - fail-safe,
  the PR waits for a human - until `regenerate-ebpf-prebuilt.sh` has
  run. Making that automatic would put a rebuilt kernel payload inside
  an auto-merging lane, which is section 5's item 2 and the owner's
  word; the script's header now states the truth of it.

### 9.5 At peak — re-checked, nothing to do

- Panic sites in the shipped source: two (`ebpf/kani_wire.rs`'s
  `unreachable!`, bounded by the verifier; a `#[cfg(test)]` helper's
  refusal). Every `.expect` is an internal invariant or a compile-time
  literal; both codecs answer `Err` with the line and the reason.
- Determinism: the only hash map in the tree is the font's glyph
  table, never iterated into output; the version report, the render
  and the config writer are byte-pinned.
- The writers the first pass fenced (the config's atomic write, the
  cooldown stamp, the config read) hold as recorded.

### 9.6 This pass's commits

1. `2681f21` — the attestation log's write fence and its four pins.
2. `7b156a8` — the minimum height's viewport arithmetic, pinned.
3. `4541bef` — the footer's retired law swept from the source comments.
4. This record, with the two corrected stale claims and the prebuilt
   tree pin re-derived for the comment edit under `ebpf/`.
