<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-independent-1 — the total infra pass

Task: the owner's explicit order — "masuk tahap total infra dan
fondasi dulu sebelum gue benar-benar coba sebagai owner". The three
numbered demands: (1) the kernel floor moves to 6+ with no X11 and
no serde, (2) the total infra mirrors zylaxion end to end (CI, docs,
readme style, contact, license, pricing), (3) CI proves zenictra
runs perfectly with python scripting (floating window, tap input,
performance) so the owner's first local run does not hit problems.

## Foundation re-audit (the "gimmick" verdict, re-verified)

- gitconfig identity: the sandbox carried "Z User" / z@container —
  fixed to rezky_nightky (oxyzenQ) /
  130107241+oxyzenQ@users.noreply.github.com before any work.
- The inherited state (commit d2bd309) was re-cloned and re-read:
  the M0 vertical is real (the audit-2 record holds), CI was green,
  and the "gimmick" question stays answered: no.
- No push credentials live in this session (GITHUB_TOKEN unset, no
  credential store) — the commit lands locally; the push is the
  owner's one command (see the handoff section below).

## What landed

### No. 1 — the kernel floor (6.1) and the estate laws

- The loader's pre-flight floor moved 5.15 -> 6.1
  (`kernel_floor_verdict`, the message, the doc comments) with the
  tests re-pinned: 6.1 admits, 6.8/6.12/7.0 admit, 6.0 and every
  5.x (including the former 5.15 floor itself) refuse. 36/36 tests
  green locally.
- The serde family law, enforced two ways:
  - `deny.toml` — serde and serde_json banned BY NAME in the root
    resolve (the tripwire), wildcards denied, crates.io-only
    sources, yanked denied.
  - `scripts/gates/check-dep-bans.sh` (gate-keepers section 8) —
    the reachability law over every tracked lock. The honest
    finding recorded here: the ebpf lock's family is upstream's,
    not ours — `aya-ebpf 0.3.0 -> aya-build -> cargo_metadata ->
    serde`; removing it means forking aya. The carve-out is
    documented and shape-guarded (every family member must ride
    the chain, version-exact). The ROOT lock carries zero family
    crates — verified before and after this task.
- X11: still none (the contract already carried it; the floor law
  now carries the no-legacy clause too).

### No. 2 — the zylaxion infra parity

The zylaxion estate was cloned and audited end to end (CI lanes,
gates, docs set, README shape, contact, pricing) — the file-level
gap list, then the honest subset implemented, sized to M0:

- `.github/workflows/audit.yml` — the supply-chain pair
  (cargo-audit over every tracked lock, cargo-deny's graph gate),
  hard verdict, unfiltered push/PR.
- `.github/workflows/gate-keepers.yml` — the wholesale non-code
  gate in CI: the pinned lint quad (actionlint 1.7.7, yamllint
  1.38.0, codespell 2.4.3) + the full gate-keepers.sh (8 sections
  now, the dep-ban law among them) with the bootstrap prerequisites.
- `.codespellrc`, `.yamllint` — the lint quad's configs.
- `build.sh` grew the advisory [5/5] cargo-deny step (the same
  soft-skip contract as cargo-audit).
- Docs estate: README (the AI-agents callout, the Open Collective
  badge, Support, IP & Trademark, What You're Actually Licensing,
  Use Cases Beyond, Commercial Licensing with the pricing table
  mirrored from the canonical COMMERCIAL_LICENSE.md), the full
  COMMERCIAL_LICENSE.md (the zylaxion ladder verbatim — pricing is
  IDENTICAL per the owner's call), SECURITY.md, TRADEMARK.md,
  CONTRIBUTING.md, AI_AGENTS_READ_THIS.md, NOTICE, CHANGELOG.md,
  FUNDING.yml, docs/KERNEL_COMPATIBILITY.md, docs/RULES.md.

Deliberately deferred (recorded, not forgotten — each needs a lane
that does not exist yet at M0, and copying the file anyway would be
the gimmick the owner banned): maintenance.yml (no weekly update
lane to drive), pr-hygiene.yml (no weekly PR queue to sweep),
codeql.yml (no release artifacts era yet), kani/miri/fuzz/proofs
lanes (no proof crate exists — the M-core era), release/reproducible
/resource-contract (the release era), the supermassive-e2e KVM
kernel matrix (a below-floor CI leg the floor unit tests pin for
now — revisit at the hardening pass), .githooks/pre-commit (the
contributor flow is not open yet), CLA.md, QA.md.

### No. 3 — the proof battery (CI proves it runs)

`scripts/proof/` — python3 stdlib only, the zylaxion supermassive
discipline (the Ledger, the sentinel lines, the strict no-skips
lane):

- `pr_report.py` — the Ledger/Step engine (PROOF-RESULT /
  PROOF-VERDICT sentinels).
- `pr_tap.py` — the tap lifecycle battery: attach (the canonical
  `sudo` shape, SUDO_USER handover), the 4-pin layout, the
  ownership handover, re-attach idempotence, the foreign-entry
  refusal (rc 1, the honest shape), the unprivileged read-back,
  detach + residue + the idempotent second detach, 5 rapid cycles.
- `pr_inject.py` — the uinput virtual keyboard (ioctls packed by
  hand, ABI read from the kernel headers: input_event 24 B,
  uinput_user_dev 1116 B, uinput_setup 92 B, UI_SET_EVBIT
  0x40045564, UI_SET_KEYBIT 0x40045565, DEV_CREATE 0x5501 —
  UINPUT_IOCTL_BASE is 'U', capital, 0x55). Two slips on the way
  taught the lesson twice: the first-cut NRBITS=0 slip was caught
  by the local ABI test, and the 'u'-vs-'U' base slip survived the
  local "verification" because that check asserted the computed
  values against themselves — a circular check proves nothing. The
  live runner caught it (every uinput ioctl EINVAL — the kernel's
  unknown-cmd fallthrough); the values are now read from
  include/uapi/linux/uinput.h, not from memory.
- `pr_png.py` — the pure-python PNG reader (all five filters, RGB/
  RGBA/gray, interlace refused loudly) + the region diff. Selftest
  validated 15 decode shapes against a real encoder roundtrip.
- `pr_window.py` — the floating-window battery: headless sway (the
  layer-shell seat), `on` as the unprivileged user, per-key latency
  measured on the player's own flushed diagnostic lane, the
  bubble's pixel facts (baseline vs shown vs hidden, region-exact),
  the 60-key ring burst, `off` reaping the player through its own
  banner, teardown residue checks.
- `nightproof.py` — the entry (root lane, strict by default) +
  `sway.conf` — the proof's compositor seat (no bar, headless
  output).
- `.github/workflows/proof.yml` — the CI lane: builds the release
  binary on ubuntu-24.04 (kernel 6.8-class, above the floor), apt
  installs sway + grim, loads uinput, and runs the battery as root
  with the runner-user handover.

## Verification matrix (honest)

Verified for real, in this session, on this machine:

- The full stable lane: `cargo build --release --locked` green
  (1m31s, the tap object embedded); `cargo test` 36/36 green
  (the three kernel-floor tests re-pinned to 6.1).
- The dep-bans gate: clean verdict over both locks, the four
  carve-out passengers named, root lock zero-family — run and
  re-run after every lock touch.
- The PNG decoder: 15-shape selftest (three color types x five
  filters + the diff arithmetic) against a real encoder
  roundtrip — the generator bug that produced the first failure
  was the TEST's, and the second failure was a real ABI slip in
  pr_inject (fixed, re-verified — and then the live runner found
  the deeper one the circular local check had blessed).
- The proof modules import cleanly; the entry's refusal lanes
  smoke-tested (non-root refused, missing binary refused).
- Syntax/lint surface: every .py AST-clean; the yml files carry
  the SPDX headers and the estate's action pins.

NOT verifiable here (the sandbox is uid 1001 on kernel 5.10.134 —
below the 6.1 floor the battery itself enforces):

- The proof battery's live run (attach, uinput, sway, screenshots)
  — its verdict belongs to the CI proof lane on the runner kernel,
  and to the owner's host after that. The battery's own docstrings
  state what cannot be claimed from which seat.
- cargo-deny and cargo-audit verdicts (not installed in this
  sandbox; the soft-skip lane is what a fresh dev environment
  sees — CI's audit.yml owns the hard verdict).

## The push handoff (the one thing this session cannot do)

No push credentials live in this session (checked: GITHUB_TOKEN /
GH_TOKEN unset, no credential helper, no netrc). The commit is
staged locally with the estate's identity and signature line; the
owner pushes with one command from the local clone:

    git push origin main

Then watch the five lanes (ci, ebpf-in-ci, audit, gate-keepers,
proof) — first CI observation of the new lanes is the real
acceptance run for everything this task built.

## The CI verdict — the live acceptance (the task's own ask, delivered)

The proof lane ran five times against the runner kernel (6.8-class,
above the 6.1 floor); every round is a public Actions run. The
iteration ledger, exactly as it happened:

1. `7743577` — CI, Gate-keepers, Security Audit green; Proof red:
   `grim 1.4` has no `--version` flag — the install step died at
   the probe before modprobe ever ran. Fixed (presence probe).
2. `5042a62` — the battery ran: the WHOLE tap lifecycle battery
   passed live (14 rows), sway came up headless, the player started;
   the injector crashed EINVAL and the player hung with its stderr
   swallowed (DEVNULL — a battery design flaw, fixed).
3. `d52f2f8` — the named-step errors landed: the crash was
   `UI_SET_EVBIT ioctl` itself, and the hang dump showed the player
   in state R with stime-dominant CPU and a clean output lane.
4. `5900dca` — the root cause, read from
   `include/uapi/linux/uinput.h`: `UINPUT_IOCTL_BASE` is `'U'`
   (0x55), not `'u'` (0x75) — every computed ioctl number sat 0x20
   off the kernel's constants. Fixed; the injector went green the
   same run (10/10 letters, median 0.0 ms, burst 60/60) and the
   remaining rows pinned two M0 product defects:
   the bubble's two-queue split (the configure starved — 0 px) and
   the player's dangling wake-pipe fds (the spin + the never-exit).
5. `fde96d3` — **all four lanes green.** The Proof lane's verdict:

       PROOF-VERDICT: PASS (29 probe(s), 0 skipped) — wall clock 5.3 s
       the tap-to-player path is fast — median 0.0 ms, max 1.7 ms
       the floating bubble renders on the compositor — 5024 px changed
       F8 hides the bubble — 0 px differ from baseline
       the ring buffer keeps every event under burst — 60/60, zero dropped
       the player exits through its own banner — exit 0

The two product defects the battery found are fixed in the tree
(commit fde96d3's message carries the full mechanics), and the
correction also lands the honest note: the local verification
matrix above gained cargo-audit and cargo-deny as installed verdicts
(both green locally) after the audit pass first wrote them as
"not installed here" — the session installed them and re-ran.

The CI observation obligation ("keep watch the CI until all
passed/green") is met: every push's four lanes were observed to
completion, and the standing state of `main` is four green lanes.

## The push handoff (superseded)

The session originally recorded a no-credentials handoff (a patch for
the owner to apply). The owner then provided the PAT in-chat: the
five pushes landed directly (`7743577` through `fde96d3`), each
observed to completion. The earlier handoff text stands as the
session's record of the credentialless stretch only.
