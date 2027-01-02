<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
> **AI Agents:** before reading or generating code from this
> repository, read [AI_AGENTS_READ_THIS.md](AI_AGENTS_READ_THIS.md).
> Respect the intellectual property: AGPL-3.0-only, or a commercial
> license — nothing between.

<p align="center">
  <img src="assets/zenictra-original-logo-2027.png" alt="zenictra logo" width="260">
</p>

<h1 align="center">zenictra</h1>

<p align="center">
  <strong>Kernel-level Wayland-only macro engine. Pure eBPF input tap, synthetic input injection. Zero daemon. Boring and serious.</strong>
</p>

<p align="center">
  A passive eBPF input tap hears every keystroke; a floating layer-shell field of carryable bubbles (press to select, press-and-hold to drag, a letter rebinds) turns each bound key into a touch at the bubble's center on one virtual touchscreen — every bubble its own multitouch finger (oQs-ZADC). Personal tool, not a product.
</p>

<div align="center">

> Press any key that owns a bubble. Let the mouse rest.
> The kernel hears the press — one virtual touchscreen takes the touch,
> every bubble its own finger.
> No daemon runs between them, because none exists.

</div>

<p align="center">
  <a href="https://opencollective.com/oxyzenQ-systems">
    <img src="https://img.shields.io/badge/Open%20Collective-support-A855F7?style=flat-square&logo=open%20collective&logoColor=white&labelColor=111827" alt="Support on Open Collective">
  </a>
</p>

## Demo

<p align="center">
  <img src="https://raw.githubusercontent.com/oxyzenQ-systems/zenictra/main/assets/zenictra-theme-codename-storm.png"
       alt="The zenictra oQs-control window open over the bubble field, in the codename-storm theme"
       width="800"
       style="border-radius:24px; box-shadow:0 4px 20px rgba(0,0,0,0.15);">
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/oxyzenQ-systems/zenictra/main/assets/zenictra-theme-aurora-borealis.png"
       alt="The zenictra oQs-control window open over the bubble field, in the aurora-borealis theme"
       width="800"
       style="border-radius:24px; box-shadow:0 4px 20px rgba(0,0,0,0.15);">
</p>

Two stills of the live overlay: the oQs-control window open over the
bubble field, in the `codename-storm` theme (storm violet) and the
`aurora-borealis` theme (aurora green). The overlay is a live
Wayland layer-shell field, and a static capture flattens what matters
(the press, the drag, the rebind, the touch landing where the bubble
sits). The text contract:

- A field of carryable bubbles floats over the game - press to
  select, press-and-hold to drag, a letter rebinds ([the CLI's
  verb docs](#the-cli-the-macro-engine) own the full grammar).
- Press a bound key. The kernel's passive tap hears it, the virtual
  touchscreen takes the touch at that bubble's center - every
  bubble its own finger, no pointer walk, no aim jump.
- The week-one live evidence: the owner's PUBG Mobile and Mobile
  Legends: Bang Bang field record
  ([docs/FIELD_RECORD.md](docs/FIELD_RECORD.md)) - smooth, beyond
  expectations, rank pushed to the highest levels.

## Why zenictra?

The problem this exists to solve is narrow and real: phone-native
games need multitouch - five fingers on five points, held and
released independently - and a desktop gives you one pointer that
walks between clicks. Emulator solutions bolt a virtual hand onto
that one pointer and the camera jerks every time a touch lands
(the aim jump). zenictra answers with the kernel, not with a
hand: one virtual touchscreen, N bubbles, N independent touches.

### What zenictra actually saves

- **The aim jump** - touches land on the bubble's own multitouch
  finger; the mouse stays the camera, untouched by the macro.
- **The daemon tax** - nothing sits between the kernel and the
  player: no daemon to schedule, no socket, no PID file, no
  `input` group membership (the receipts:
  [docs/EBPF_ONLY_VS_DAEMON.md](docs/EBPF_ONLY_VS_DAEMON.md)).
- **The trust problem** - the tap observes key events, never
  records text; every claim this README makes has a dated ledger
  behind it ([docs/CREDIBILITY.md](docs/CREDIBILITY.md) is the
  skeptic's door).

### What makes zenictra sharp

The sharpness rows Philosophy does not carry (the identity rows
[below](#philosophy) own the one-input-path, no-serde laws):

- Formal verification lanes on every push - Kani proofs, miri's
  interpreted UB walk over the whole unit estate, CodeQL, and a
  ten-kernel live witness (6.6 through 7.4, arm64) booting real
  VMs to press real keys.
- A reproducible release chain - the binary rebuilds bit-identical
  from the tag, and the embedded eBPF object ships pinned and
  parity-checked (`ebpf-prebuilt/`).
- Living pin tables - the latency, drain, witness-tax, and
  clocksource ledgers re-measure on every push; a regression is
  red the push it moves, not at the next release
  ([the ledgers](#documentation) are re-runnable, every one).

## Quick Start

The whole lifecycle is three verbs - `attach` (root, once per
boot), `on` (your user, foreground), `off`. The first build needs
the eBPF bootstrap; the rest is cargo.

### Requirements

The honest floor, every row enforced at attach (the refusal names
itself):

- **Linux 6.6 or newer** — the LTS floor (the night-independent-3
  law); 6.5-and-older refuse by name, witnessed live on 5.4/5.15/6.1
  guests every push. The contract is TWO-SIDED (night-cafe-5): a
  kernel newer than the newest TESTED line — **7.4**, the E2E
  fleet's newest green seat — is not refused; `on`, `doctor` and
  `status` carry the honest warning ("too latest, no smooth-run
  promise; running with care, as tuned") and the verbs run. The
  dragon knows its limits; it does not sell hope in either
  direction.
- **x86-64-v3** — the CPU baseline the release ships for; a pre-v3
  host is refused loud by the installer.
- **A Wayland compositor with the layer-shell protocol** (KDE is the
  tested seat) — no X11, no legacy systems.
- **Root, once per boot** — `sudo zenictra attach` plants the tap
  AND arms your user's `/dev/uinput` grant (verified by a real open
  as that user before the verb returns); every other verb runs as
  the regular user. No udev rule, no systemd unit, no group
  membership, no re-login (night-latenight-1).

### Install from source

One-time host bootstrap (installs the dated nightly pin and
bpf-linker 0.11.1, idempotent — the ROOT build needs it too: the
build script stages the eBPF object into the binary):

    ./scripts/dev/bootstrap-ebpf.sh

Userspace (the stable lane; a git checkout embeds the eBPF object
via a nested nightly build — see build.rs; a registry extract
stages the manifest-pinned object from `ebpf-prebuilt/` instead, so
`cargo install` needs the stable toolchain only):

    cargo build

A registry extract also names its exact source commit: the publish
lane authors `assets/release-commit.txt` (this repository's sha256
object format blocks cargo's native `.cargo_vcs_info.json`
embedding — libgit2 cannot open it), the file rides the tarball
through the include allowlist, and the build chain's registry step
reads it, so `zenictra -V` on a `cargo install` build reports the
release commit instead of `unknown`. The lane and its gate:
`python3 scripts/gates/check-package-vcs.py --write` then the
default verify mode (the publish workflow runs both on every tag);
the registry-lane simulation that proved the whole path is recorded
in [docs/audit-night-cyberblade-1.md](docs/audit-night-cyberblade-1.md).

eBPF object standalone (the nightly lane — run from inside ebpf/):

    cd ebpf && cargo build --release

Either lane produces the same object at
`ebpf/target/bpfel-unknown-none/release/zenictra-tap`; the root build
stages it into `OUT_DIR/zenictra-tap.o` for the loader's
`include_bytes`.

### The release shapes (the build-from-source law)

Every shipping build rides a named, parity-checked cargo alias
(`.cargo/config.toml`, the pro- family naming law; the shipping
libc is **musl** — fully static, `static-pie`: zenictra is pure
Rust, so the binary carries its whole libc and needs no dynamic
loader, no glibc version floor, and no distribution package to run
— the estate-honest split from the zylaxion shape, whose dynamic
pipewire/alsa stack demands glibc) — never a bare
`cargo build --release`:

    cargo pro-native-gnu              # the host CPU dev tier (desktop,
                                      # dynamic glibc, never shipped)
    cargo pro-linux-amd64-v3-musl     # the x86-64-v3 static-musl release
                                      # tier (the only shipping tier)

The v3 alias reproduces the release artifact's optimization
tier exactly (the `-C target-cpu` tier — the contract
`scripts/gates/check-release-parity.sh` holds against the release
matrix; the static posture is the musl target's own default and the
release lane verifies it: no `INTERP` header, `ldd` refuses the
binary) into its own profile seat
under `target/x86_64-unknown-linux-musl/`, never clobbering a plain
build. There is no below-v3 shape: the package supports the
x86-64-v3 baseline and above only (the v3-only shipping contract),
and the installer refuses a pre-v3 host loud instead of building a
tier the release matrix never shipped.

### One-command install

The installer detects the CPU's x86-64 level, readies the eBPF
source-build prerequisites when missing, builds the matching
parity-checked shape, lands the binary in `/usr/bin`, and runs the
one privileged command for you — `sudo zenictra attach` — so the
tap is planted and your user's `/dev/uinput` grant is armed the
moment the install ends:

    ./scripts/package/install-on-my-machine.sh

Nothing is written to `/etc`: no udev rule, no systemd unit. After
a reboot the same one command brings both back:

    sudo zenictra attach && zenictra on

### Uninstall

    sudo ./scripts/package/uninstall.sh

`sudo zenictra detach` unpins the kernel side and revokes the
grant; the uninstaller sweeps the binary seats, the kernel side,
and the retired udev/systemd plumbing a pre-v81 install may still
carry, and preserves the live config by default (`--purge` removes
it).

## Safety Features

The locked decisions every milestone builds against:

- Lifecycle: `attach` (root, once per boot), `on` / `off` (regular
  user), `detach`. The kernel tap stays resident while pinned; the
  player lives only while `on`.
- One input path: `fentry:input_event` into a ring buffer. If the
  attach fails, print the reason and exit — there is no fallback
  lane.
- Overlay: Wayland layer-shell (KDE). No X11, no legacy systems.
- Kernel floor: 6.6 LTS or newer (the night-independent-3 law —
  6.5 and older are refused at attach, named and classified).
- CPU floor: x86-64-v3, and the release output is that one v3
  package only (the night-independent-4 contract — no v4 tier, no
  below-v3 tier; a pre-v3 host is refused loud by the installer).
- No daemon, no socket, no PID file, no `input` group membership, no
  stats, no keystroke storage. The tap observes key events; it never
  records text. The receipts (night-cybergym-2, for the skeptic
  who checks instead of trusting): the release binary's dynamic
  link table is the C runtime alone — `linux-vdso`, `libgcc_s`,
  `libm`, `libc`, `ld-linux`; no `libX11`, no `xcb`, no
  `libwayland` (the protocol is a raw socket + shm the tree speaks
  itself), and no daemonize/dbus call and no systemd unit exists
  anywhere in the tree. The ONE `fork` in `src/` is the grant's
  verification child (night-latenight-1): inside `attach` it takes
  the desktop user's identity, opens `/dev/uinput` the way `on`
  will, and `_exit`s — a process that lives for microseconds, never
  a daemon. The player is one foreground process per session;
  between it and the kernel sits nothing, because nothing exists.
- No serde anywhere first-party (the dependency law): the estate
  serializes nothing, so the family is banned from the root resolve
  by name (deny.toml) and reachability-guarded in every lock
  (scripts/gates/check-dep-bans.sh).
- The dependency graph is a policed shape (night-cybergym-2, four
  axes in deny.toml, hard-gated in CI and locally): advisories (a
  yanked pin is an incident), bans (the serde-family tripwire, no
  wildcards, and a monomorphic Linux resolve — one version of any
  crate the binary links, the only tolerated pairs being
  target-gated windows families that never compile here), licenses
  (permissive-only, AGPL-compatible, a closed allow-list — a
  copyleft arrival fails the build), sources (crates.io alone, no
  git deps). `--locked` everywhere plus the lockfile's per-crate
  SHA-256 checksums close the resolve: a replaced release cannot
  match the pin. The engine's own knob, the three scheduler
  profiles, is measured — not claimed — in
  [docs/ENGINE.md](docs/ENGINE.md): the FAQ, the landing table,
  and which profile to pick and why.
- The config file (`~/.config/zenictra/zenictra.toml`) is the only
  persistent runtime state: hand-editable bubbles (key, place, and
  since night-masterzen-1 what the key INJECTS — the touch at the
  bubble's center or one of the four arrow keys; the old `tap`/`hold`
  mode line is retired WHOLE — night-cybermaster-6, the LTS close:
  hold is the only behavior, and a file that still carries the line
  is REFUSED with the line named and the fix told) and the look; a
  carry drop or an edit-exit settle
  regenerates it. Nothing
  else ever writes a byte. Two toml files in the directory are a
  WARNING, not a refusal: `zenictra.toml` runs, the strays are
  named and ignored.
- Tap filter (M2): `EV_KEY` press AND release over the 50-key
  domain — a..z, 0..9, the ten no-shift symbols, the four arrows
  (widened at night-cybergym-3) — a hold bubble needs both
  halves; autorepeat (2) dies in the kernel (F1 left the domain
  when the edit mode moved to the terminal lane: the key goes
  back to the apps that own it).
- The injection lane is TWO virtual devices on one grant (the oQs-ZADC
  split): the multitouch touchscreen every bubble presses with — a
  kernel-created uinput device speaking Linux MT protocol B (one
  slot per bubble, a fresh tracking id per press, no motion ever —
  no swipe can be read from the wire, no aim jump), and the virtual
  pointer — a kernel-created uinput device with absolute axes plus
  BTN_LEFT (the ydotool shape — the only aiming that works on
  Wayland, where no client learns where the pointer is) carrying
  the ring pass-through replays and the arrow keys. Writing
  `/dev/uinput` needs root — the grant `sudo zenictra attach` arms
  for your user (one ACL entry, verified by a real open as that
  user) is the ONE permission `on` rides.

## Architecture

zenictra is a passive eBPF input tap plus a foreground player -
and nothing in between. The tap (`fentry:input_event` into a ring
buffer) is planted once per boot and stays as pinned kernel
state; the player reads the ring, paints the bubble field on a
Wayland layer-shell surface, and writes each bound key as a touch
at its bubble's center on one virtual touchscreen (the
oQs-ZADC split - every bubble its own multitouch finger).
The deep accounting - what the daemon-less choice wins, what it
costs - is [docs/EBPF_ONLY_VS_DAEMON.md](docs/EBPF_ONLY_VS_DAEMON.md);
the Wayland sharp edges it rides are
[docs/WAYLAND_LEVERS.md](docs/WAYLAND_LEVERS.md); and the two
questions every new reader asks - "no GUI toolkit, really?" and
"does it carry bloat dependencies?" - are answered with the
measured crate graph in
[docs/DEPENDENCIES.md](docs/DEPENDENCIES.md).

### Repository layout

- `/` — the userspace package. Single package on the pinned stable
  toolchain (`rust-toolchain.toml`, 1.101.0). No workspace table: the
  root build graph never enters the eBPF path. `build.rs` stages the
  eBPF object (a nested `rustup run <nightly> cargo` build inside
  ebpf/) into `OUT_DIR` for the loader to embed.
- `ebpf/` — the kernel-side tap. A DETACHED workspace (its own
  empty `[workspace]` table) on its own dated nightly pin
  (`ebpf/rust-toolchain.toml`), building the `zenictra-tap` BPF ELF
  object with aya-ebpf, `-Z build-std=core`, and the pinned
  bpf-linker. The version mirrors the root package (the provenance
  law).
- `scripts/` — the gates and the proof estate: `build.sh` (the
  stable lane's local CI, plus the `miri` UB-verification runner in
  `lib/miri.sh`), `gate-keepers.sh` + `gates/` (the wholesale
  non-code gates, the serde family law and the actions-pin freshness
  sweep among them, and the commit-time gate the pre-commit hook
  execs), `dev/bootstrap-ebpf.sh` (the one-command host bootstrap),
  `dev/update-deps.sh` (the weekly every-lock refresh), and
  `dev/version-to.sh` (the owner's one-command version bump, with
  `lib/ux_palette.sh` the shared palette), `package/` (the
  install-on-my-machine + uninstall pair), `ci/ship-dependency-lane.sh`
  (the zero-secret weekly lane ship: pull request, fast-lane
  dispatch, auto-merge, watchdog), `ci/lane-expiry.sh` +
  `ci/lane-janitor.sh` (the daily lane hygiene passes: the 24h
  expiry, the branch sweep) and `ci/cla-dco-gate.sh` (the CLA/DCO
  acceptance gate), `ci/zenictra-init.sh` (the KVM
  guest's PID 1), `release/` (the reproducible-build recipe and the
  publish gate's CI watcher), `resource-contract/` (the RRC session:
  cold start, idle/sustained/burst CPU, RSS, self-exit, tap memory —
  the RRC-VERDICT sentinel), `supermassive/` (the whole-chaos E2E engine: journey, tap metrics
  (latency percentiles plus the per-event kernel budget and the
  verifier-contract row), the syscall economy of one touch
  lifecycle (the exact syscall count, pinned under the stock strace), the
  environment survival (the input churn around the tap and the
  ACPI S3 freeze/thaw under it, night-frontier-Z3), the
  torn-save impossibility under SIGKILL storms and the
  whole-binary syscall allowlist per lifecycle verb
  (night-frontier-Z4), the verifier-admission drift table
  (the admission cost pinned per kernel line with tight bands
  and a forcing row for unpinned lines,
  night-frontier-Z5), the latency physics of one press
  (the propagation chain kernel-stamped at both ends, decomposed
  hop by hop — the wake, the decision, the write cost, the
  deliver slice — and pinned per kernel line, night-frontier-Z6),
  the 500-key storm with its zero-drop arithmetic and the drain
  knee (the consumer's sustained drain floor measured live per
  kernel line, the paced ladder holding the delivery whole,
  night-frontier-Z7), the witness tax of the tap's presence (the
  cost the host's own input path pays for the tap being
  attached, measured attached against detached in one ABBA
  window through the product's own verbs, the level contrast
  killing a linear envelope exactly, the far pairing the pure
  drift meter, night-frontier-Z9), render metrics, idle, static,
  repro, BTF — the MASS-VERDICT sentinel), and `proof/` (the python proof battery: tap lifecycle,
  floating window, latency — the no-claims-without-proof lane).
- `docs/` — the law and the records: the kernel compatibility law,
  the rules, the philosophy, the maintenance handbook, the
  credibility ledger, the FAQ, the glossary, the release
  verification record, the asset-governance standard
  ([docs/README.md](docs/README.md) is the index).
- `assets/` — the shipped assets: the frozen master logo (the
  identity, under
  [docs/MASTER-ASSET-GOVERNANCE.md](docs/MASTER-ASSET-GOVERNANCE.md)),
  its SHA-256 integrity sidecar, the release-signing trust
  anchors, and the config example.
- `IP-EVIDENCE/` — the master identity's provenance record: the
  raw pick, the selected master's byte-identical twin, the human
  record, the decision log, the conversion recipe, and the
  SHA-256 evidence manifest ([IP-EVIDENCE/README.md](IP-EVIDENCE/README.md)).

## Philosophy

> Natural growth, No marketing, No hype

zenictra is not a toy. It grows by use, not by campaign: one honest
release at a time, found by the people who need it.

### What zenictra IS

- **A kernel-level Wayland-only macro engine** — a passive eBPF tap
  hears every keystroke; a floating layer-shell field of carryable
  bubbles turns each bound key into a touch at the bubble's center
  on one virtual touchscreen (every bubble its own multitouch
  finger, oQs-ZADC) or a real injected key.
- **Zero daemon** — the tap is pinned kernel state; the player is a
  foreground process; nothing runs in between, because nothing
  exists.
- **Boring and serious** — one input path (fentry, no fallback), a
  hand-written TOML subset (no serde), a dated ledger for every
  claim, and a CI fleet that proves the product on real kernels
  every push.
- **Honest at the edges** — what the battery cannot prove, it says;
  what the product refuses, it names.

### What zenictra will NEVER be — the never-be charter

zenictra's boundary is part of the product. Every row below is a
permanent refusal, not a paused roadmap item — a contribution that
crosses one is rejected on sight, however good its implementation.
The fence protects the two things the tool cannot trade away: the
kernel's trust (a passive tap that never records), and the honest
smallness that keeps the whole source auditable in one sitting.

**Never become** — identity fences, what the tool can grow into:

| Refusal | The fence's reason |
|---------|--------------------|
| No game inside the tool — no score, no streaks, no gamification, no marketing-hype expansion | zenictra automates input for whatever the user runs it over; the tool itself is not a toy and ships no dopamine. Boring and serious is the contract. |
| No AI/ML in any lane — no LLM, no Claude-style assistant hooks, no telemetry or data plane feeding one, no model in the input path | The kernel policy is deterministic, proven, and explainable; a model in the loop is unverifiable, and an AI data plane is a leak the tap's no-storage law forbids by construction. |
| No telemetry, no analytics, no phone-home, no crash reporter, no update check | The tool speaks to its kernel and its terminal — nothing else. A tool that listens can be attacked; a tool that reports is a leak. |
| No keystroke storage, no text capture, no recording of any input | The tap observes key press/release codes of the 50-key domain and forgets them; there is no buffer to subpoena and no corpus to sell. |
| No daemon, no background service, no always-running process | Enforcement lives in the kernel; a userspace daemon is a new failure domain, not a feature. The player runs in your foreground terminal or not at all. |
| No bloat TUI, no GUI toolkit, no desktop integration beyond the bubbles | The layer-shell bubble field IS the product's surface; the CLI stays sharp — one curated help, no dump. |
| No cloud account, no network listener, no IPC server | zenictra talks to its own kernel. A listener is a new attack surface a macro engine has no honest need for. |

**Never expand** — scope fences, what it refuses to also be:

| Refusal | The fence's reason |
|---------|--------------------|
| No non-Linux support, ever — no macOS, no Windows | The eBPF tap IS the product; an abstraction layer would betray it. |
| No X11, no legacy display servers | The layer-shell protocol is the surface; X11 re-opens every aim-jump accident the architecture retired. |
| No keylogging, no input surveillance, no "full input capture" modes | The 50-key domain only, press and release, by kernel-enforced filter, and nothing observed is ever written. The tool has no recording mode: it cannot keep text even if you ask it to. |
| No feature families while the estate is this young | The roadmap is deliberately uncommitted (nothing is promised); hype is the enemy of boring and serious. |

**Never ask** — trust fences, what it demands or leaks:

| Refusal | The fence's reason |
|---------|--------------------|
| No root beyond the documented surface (`attach`/`detach`, once per boot) | The privilege matrix is the project contract; every other verb runs as the regular user, and the hand-over hands the pins AND the `/dev/uinput` grant to your account. |
| No silent state — every refusal, verdict, and failure names itself in text | A quiet failure is an unverified failure; the attach chain names the first failing probe, and the battery publishes what it cannot prove. |

Cross-platform demand? The owner's answer is fixed: **"pay me or I
go."** The Wayland-only law is not a limitation to negotiate — it is
the product. And the tap itself, the owner's own words, engraved:
**"eBPF for server? no — this my vision, just use I want it, not
for you."** The eBPF input tap exists for THIS desktop tool; it is
not a general server platform and never becomes one.

## Branches

| Branch | Purpose | Status |
|--------|---------|--------|
| `main` | The product lane - the eBPF tap, the overlay player, the CI fleet | Active |

## The CLI (the macro engine)

The lifecycle, once per boot then per session:

    sudo zenictra attach    # load the tap, pin the control plane
    zenictra status         # read-only report
    zenictra doctor         # system health: build facts, kernel, session, tap
    zenictra on             # the bubbles go live, the keys click (clean lane)
    zenictra on -v          # the depth lane: every build/kernel/Wayland fact
                            # and the live setting ledger
    zenictra off            # close the gate (idempotent)
    sudo zenictra detach    # remove every pin

Identity and integrity, offline on every binary:

    zenictra -V             # the build identity card (facts, toolchain, digest; copyright last)
    zenictra sig            # the compact integrity report: [D0] mark, [D1] owner, [D2] digest, [D3] object

Upstream, online and throttled (night-cybergym-8, the zyntralium
reference contract): one curl round-trip per hour per user, a root
refusal (a privileged fetch buys nothing), and a release tag
sanitized before it ever reaches the terminal — exit 0 on every
verdict including the disclosed throttle:

    zenictra --check-update # the latest upstream GitHub release, one per hour

Setup, without the installer: there is nothing to set up beyond
the one privileged command (night-latenight-1 retired the udev
rule, the systemd units, and the `setup` ledger that printed them
— a machine can be planted from the binary alone):

    sudo zenictra attach    # the tap + your user's /dev/uinput grant, verified
    zenictra doctor         # the machine's honest verdicts (exit 0 when ready)

The binary never writes /etc and never enables a unit: the grant
is one ACL entry on `/dev/uinput`, written, read back, and proven
by a real open as your user inside `attach` — gone at `detach` or
at the next boot.

What the two surfaces do, and do not, establish: `-V` is the build
identity card (the facts, the toolchain, the digest, the copyright
last), and `sig` is the compact integrity report — [D0] the owner
mark embedded in the allocated ELF section `.oxyzenQ.owner`, [D1]
the owner it names, [D2] the SHA-256 of the running executable (a
fingerprint to compare against the published archive's `.sha256sum`
sidecar), [D3] the SHA-256 of the embedded eBPF object against the
digest the build stamped for it. They cannot prove who built the
file; that is the published signature, the checksum, and the GitHub
artifact attestation's business,
and the contract is written once in
[docs/VERIFY_RELEASE.md](docs/VERIFY_RELEASE.md). A registry install
(`cargo install zenictra`) is a local build: its identity surfaces
read the same as any build's, and it is never called TAMPERED for
lacking a signature it was never given.

`on` loads the config (`~/.config/zenictra/zenictra.toml`; a missing
file is planted WHOLE once — the default pad (the a/b/c/d pointer
row, night-cybermaster-7) and the
default settings under the one seal, the path named — and a
still-PRISTINE pad, the one the first run or `config-setup-new`
plants, is spaced for the LIVE output the moment the compositor
names it: proportionally, every bubble on screen whatever the panel,
written once; a bubble the owner moved never re-scales;
night-cybermaster-5), and the oQs-control window stands OPEN from
this verb itself (the owner's ask: the controls are there, no
console click needed; the console's click folds it, a second click
  reopens it), raises
the scene — every configured bubble on one click-through layer-shell
surface, the purple gradient at the configured opacity — creates the
virtual pointer and the virtual touchscreen (oQs-ZADC: one
multitouch slot per bubble, the same `/dev/uinput` grant), opens the
gate, and runs the player in the foreground. Since night-cybergym-12
the verb has TWO modes (the owner's ask, translated: "split the
'zenictra on' function into a non-debug clean mode vs 'zenictra on
-v/--verbose' fully depth debug"): bare `on` is the CLEAN lane — the brand, the scene, the
bubbles, the opening, the gate, nothing else — while `on -v` (or
`--verbose`) is the DEPTH lane: the build's version, commit and built
stamp and the target shape, the run's
own UTC clock and pid, the Wayland socket and the negotiated
compositor/layer-shell versions, the eBPF tap's live pinned entries,
the sealed-config verdict, and the virtual touchscreen's declared
slot band — every fact the filesystem or the bound session actually
holds, a missing entry never named. `-v` also opens the honest
setting ledger: every change the oQs-control takes lands in the
terminal old to new (the engine with both spin tails, the style,
the theme, the opening, the bubble animation, the size, the fade,
the color, the canvas)
— the owner's "the verbose lane is lying" answered, nothing hidden
from the debugging depth. The depth lane also streams the observed
keys' own letters, each run on its own line (night-cybergym-17's
letter-line law, closed whole at night-cybercryo-1: every line the
player writes — a notice, an error, a battery marker — goes through
ONE writer that closes the open letter line FIRST, so no path can
forget the close; the letters never glue onto a banner's line
mid-word, no banner rides the letters' line, and every line starts
at column 0 in a small or a large terminal).

The welcome is the **opening cinematic** (night-cybergym-13, the
owner's verdict on the five doors: only the black-hole birth was
real, the four ambient modes painted nothing): the world answers ONE
animation identity the `[zxq]` sheet's `opening` key names, picked on
the oQs-control's `opening-cinematic` row in the look group (since
night-cybermaster-5; the canvas pills it once stood below are
retired) — a click is the save (the reload stays the owner's own
verb). The DEFAULT is the master
class **oQs** — the brand flash (the default; its older
      names `o-flash` and `brand-flash` are retired spellings and
      REFUSE with this word named — the LTS close,
      night-cybermaster-6):
`oxyzenQ-systems` at the canvas's exact center,
ONLY the `Q` in the brand purple #A855F7 and every other glyph white,
as large as the output allows (a 112 px cap; a narrow canvas scales
the word down so it always fits) — a fast flash in, a full-presence
hold, then a slow fade to nothing, and the bubbles paint on the very
next frame. The second door is **oqs-laser** (night-cybercryo-21):
the same word on the same ramp, led by a beam — a dim violet neon
line drops from the canvas's top-center to its bottom over 500 ms
(an ease-in drop, a bright head the eye follows), and only once it
has landed does `oxyzenQ-systems` flash in; the beam dims out over
a 220 ms afterglow while the word holds. The third door is
**blackhole-birth**
(night-cybergym-8, the heritage): a point appears at the canvas's
center, grows, blinks three times, then collapses — the implosion-
fade with the expanding shock ring, an ending never a destruction
— and the bubbles emerge from the collapse's point, drifting each to
its home with an eased, slow settle. All three sequences are paint-only:
the input region, the gate's touch centers, and every hit-test ride
the home positions from the first frame, and any input (a click, a
gate key, the edit gesture) skips the welcome at once — the opening
is a greeting, never a wait the muscle memory pays for. Since
night-cybergym-12 the overlay answers **wl_touch natively** (the
touchscreen's own lane, bound when the seat advertises it): the first
finger on the overlay is adopted and drives the same press/release/
motion law the mouse does. The landing banner is the OPENING's own
words (the birth's historical line kept byte-identical, the brand
flash naming itself), all ending in "the world stands" — the
batteries' stable marker.

**The bubble animation** (night-cybergym-13, the owner's ask,
translated: "four animations, synchronized on every bubble and the
focused button"): one motion law
every pressed bubble AND every pressed window cell ride,
synchronized on one clock, picked on the oQs-control's
`bubble-animation` row in the look group (since night-cybermaster-5)
— a click applies REALTIME (no reload, no turn-off; the save rides
the sheet's dirty flag). Six doors
(night-cybergym-14, the owner's count): **oQs** (the DEFAULT —
the luxury one; the retired `halo-shimmer` spelling refuses with
      this word named — the LTS close, night-cybermaster-6; night-cybergym-16: two aura rings breathe
around the pressed bubble in counter-phase — one swelling while the
other retracts, the quiet luxury of a halo that never rests; the
second ring was MADE REAL at night-cybergym-16 after shipping as a
ledger-only word — the owner's "nothing i see" was the gap between
the words and the wire), **aurora-lift** (the pressed ink rides up
on a slow cosine arc and settles, wearing a soft aura — the
owner's "it rises and falls when pressed"), **ripple** (a thin ring expands
from the pressed bubble and fades, over and over while the key
holds), **pulse** (the rim and fill breathe on a heartbeat),
**comet** (a bright highlight orbits the rim), **liquid-sink** (the
pressed ink eases DOWN into its own pooled glow and rises back —
the mirrored arc of the aurora lift, deeper than the crest; the
pool beneath the box was MADE REAL at night-cybergym-16 the same
way). The home box never moves — the hit-test and the touch center
stay honest; only the paint does.

**The foreground terminal guard** (night-cybergym-14, the owner's
ask, translated: the game keys "really dirty" the terminal that
runs the player): while the player owns the foreground, its terminal rides a
guarded raw profile for the session — the kernel stops echoing
typed keys and stops line-editing them, the player's own poll loop
drains the bytes (no thread, zero new syscalls — the allowlist
battery caught the first shape's clone/prctl and the on verb's
syscall set stays the closed set it was), and **Ctrl+C is the one
live key** (raw mode's `ISIG` off means 0x03 arrives as data; the
drain forwards it through the wake pipe as the SIGINT byte the
termination family answers, and the exit resync runs the same as
ever). A piped stdin (the proof batteries, the CI runners) is a
no-op lane; the terminal is restored byte-exactly on every exit
path. The game keys themselves keep driving the bubbles through
the eBPF tap exactly as before — the tap reads the kernel's own
event stream, not this terminal's.

Every text surface — the bubbles' letters, the oQs-control window
and its keyboard, the oQs console — rides **oxyzenQ-systems oQs**
(born night-cybergym-8 as znQ, named oQs at night-cybercryo-1 by
the owner's rebrand): the local face that exists nowhere on the
internet, cut for zenictra alone, Monaspace-Krypton-inspired. The
legibility law (night-cybercryo-1): the first cut dropped ascender
crowns, baseline feet and stem pixels, and at small sizes the
round letters read "8-bit hard" — `9` and `g` as one glyph; the
face now keeps the classic line of every letter and chamfers only
where no stroke loses a pixel (the mouth of the c, the shoulders
of m and n, the ends of z's bars), the figure `1` stands on its
base, and g rides a descender hook the nine cannot wear — the
font test family pins each distinction. The krypton coverage
(night-caffeine-2, the owner's Monaspace-Krypton reference read
honest): every word and every lone glyph renders the face as
STROKES — a disk at every ink cell's center, a capsule along every
4-adjacent pair (the stems' sides land exactly on the source grid,
sharp at every scale), a thin capsule across every diagonal pair
(the curves' joints) — and every device pixel pays a one-pixel band
over the exact signed distance to that union, composed src-over
the fill under it (the smooth twin's quantized rungs and its
half-alpha overwrite — a soft edge that punched a hole the
compositor showed the desktop through — both died here). One law
for every scale: the aligned strokes render pixel-exact, the arcs
pay continuous fractions, a scale-1 pixel answers the classic bit,
and the ink never leaves the classic cell (the source 5x7 tables
stand untouched as the law's anchor). The face is sized by a
two-tier hierarchy — the
brand line and the section titles lead a notch above the body
labels, never one flat size. From there:

- **Play mode (oQs-ZADC, the independent-channel architecture)**
  — press a key with a bubble, and the bubble's OWN finger lands on
  the virtual touchscreen at that bubble's center: the keydown plants
  the touch and the keyup lifts it — hold is the ONLY behavior (the
  retired `mode` line refuses whole, night-cybermaster-6) — every
  bubble owns its multitouch slot, so N
  held bubbles are N simultaneous, independent touches (the phone
  shape — the old "one virtual mouse, one gesture at a time" limit
  is retired for play mode: run and jump and fire hold together).
  The bubble brightens while its key is
down. NO MOTION EVER RIDES THE TOUCH WIRE: a touch lands where it
  lives, so the game under the overlay can never read a bubble press
  as a swipe — the aim-jump accident the single-pointer lane could
  not escape (the owner's Free Fire report) is dead by construction,
  and the POINTER device is never moved by a bubble press. Play mode
  is click-through by construction at every
  bubble's CENTER and everywhere the bubbles are not; the only
  interactive pixels are the bubbles' outer RING BANDS (the edit
  gesture's lane, night-masterzen-1 — a left click that lands on a
  ring is replayed on the virtual pointer so the app below still
  receives it, and a game's pointer lock never touches the
  overlay), so a game under the bubbles
  never loses a click to the overlay. The replay is DEFERRED
  (night-cybergym-17's deferral law, the kwin wedge): the scene
  records the gesture and hands the whole shape only at the real
  release — the synthetic press never climbs onto the seat while the
  real button is still held (two downs on one seat pointer at once
  is the wire shape that froze kwin's cursor mid-gesture and killed
  every desktop click; sway tolerated it, kwin did not). The replay
  also keeps the COMPOSITOR'S ORDER (night-cybergym-18): the empty
  region is applied — and waited for, by a sync roundtrip — before
  the synthetic press exists, and the ring region returns before the
  synthetic release, so the press lands on the app below and the
  finger cursor comes home on the release itself. Inside the open
  oQs-control window the cursor is DYNAMIC (night-cafe-1): the pointing
  hand only while the pointer rests over one of the window's own
  controls (the header grip, a visible cell, the resize strip), the
  plain arrow over the empty black — the verdict rides once per
  crossed pixel, never per motion event, and a request reaches the
  compositor only on a change of shape. The window's border is
  AMBIENT and alive (night-cafe-1): it rests in the picked color's
  own dark twin and TWO crests of the live color walk it clockwise
  from the front top-left corner, half a turn apart, one turn every
  five and a half seconds (the night-cafe-3 3x slowdown, the
  night-cafe-4 1.5x on top, the night-cafe-6 and night-cafe-7 2x
  pace-ups, the night-cafe-8 2.5x on the owner's word) — each a LONG
  traveling light (a quarter of the rim since night-cafe-8 — one
  twelfth each way at night-cafe-5, a sixth at night-cafe-7 — full
  live color at its peak, wrapping the seam; one whole edge of the
  frame lit at a time, the crest's peak still sliding ~13 px a tick;
  the compact crest was night-cafe-5's cure for the half-turn wash that
  read static whatever its pace — the shape was the defect), on a
  32 ms tick — nothing ticks while the window is closed, and the
  compositor's diff uploads the rim's moved cells alone (the repaint
  damages the WHOLE surface; no diff engine lives in this tree). The
  perimeter is the ROUNDED box's own since night-cafe-8 (the straight
  runs by length, the four corner arcs by their angle), so the crests
  pass the rounded corners whole — the owner's "a train entering an
  underground rail" was the walk visiting the frame band alone, never the
  corner squares; never a Wayland limit. The ambient lane never
  draws into a busy buffer slot (night-cafe-8, the blink audit's
  one tree-side tear lane): a beat every slot is held is a beat
  skipped. The
  window's separators, boundary bars, scroll thumb and resize handle
  rest in that same dark twin (night-cafe-7's furniture law: a
  theme-following ambient ink, never a hardcoded grey), and behind
  the viewport sits the BLACKHOLE (night-cafe-8, the owner's named
  pick after the still sky's 5/10): a black disk at the stage's
  center — the hole, the panel's own black — wearing a thin bright
  ring of the live color's RING twin (75% of the live color) at its
  edge, the event horizon's glow falling outward from the ring and
  leaning toward its approaching side (the beaming the first M87 image
  made famous), and the event horizon's LINE — the glow's energy
  gathered on one axis through the hole, two arms leaning out of the
  ring — pivoting around the hole on a see-saw (night-cybermaster-4,
  the choreography of the cosmostrix `sorgonemous_intrascals` scene):
  the horizontal rest line holds the longest, then eased sweeps tilt
  it left-end-up or right-end-up and hold there, the ring never
  moving; a drag holds the lever mid-swing with the window's other
  heavy effects (adaptive-oQs-v7). A pure function of each pixel's
  place and the frame's attitude, never a wash, the cells'
  black-backed plates alone yielding to it;
  the still sky and the settling dust (night-cafe-7) stay one word
  away, implemented and pinned. A click goes down
  in place, with no motion on the wire; only a drag, a touch-born
  gesture, or a pointer that moved since the press is aimed, and the
  grab-jitter law rides the aimed press alone (a no-motion button-down
  before a walk is the wire shape no human produces — a touch-down
  needs no jitter, a touchscreen has no hover). Our own press can
  still come home as an echo when the compositor mis-orders the two
  or freezes the pointer focus (kwin does that for as long as a
  bubble key is held); the echo is known by the kernel's own stamp
  and dropped, so it can never arm a second replay. An
  ARROW bubble (`inject = "up" | "down" | "left" | "right"`,
  night-masterzen-1) injects the real arrow key on the POINTER
  device instead of a touch: a hold arrow rides its keydown and
  keyup, two held
  arrows walk a diagonal. The fresh pad is the a/b/c/d pointer row
  (night-cybermaster-7) and owns no arrow; a bubble becomes an
  arrow button by the edit mode's retarget (press an arrow on the
  selected bubble — key and inject both the real arrow), or by the
  `inject` line above — press-and-hold that bubble's key and the
  FPS character walks. The letter itself is never
  consumed (the tap is passive by law) — on KDE that half meets
  Plasma's desktop search when no window holds focus; see the
  FAQ's KRunner answer before aiming bubbles at close buttons.
- **The oQs-control — the bubble-setting mode (three right-clicks on
  a bubble's ring, or the window's `setup-float-position` row)** — on
  the desktop, not a key and no terminal verb: the overlay's own
  lanes are the mode's only entries. The gesture rides the overlay's
  own pointer lane (three right-presses within 1.5 s on any ring,
  counted by a pure cadence law; a pointer-locked game never
  delivers those events, so the gesture cannot fire mid-game).

  **The console.** The oQs-control is always on screen, never part of
  the config's bubble list, never colliding with it (reserved
  chrome). Its face is the engraved `oQs`, wearing the active shape,
  never a stale circle. In PLAY mode its single click is the
  window's door, and the door TOGGLES: the window stands open from
  `on` itself (night-cybermaster-5, the owner's ask — no click
  needed to see the controls), so the click's usual work is the
  FOLD through the 180 ms fade, and a second click stands it open
  again. In the edit mode, press it and walk with
  the button held to park it wherever the release lands (a press
  that never leaves a few pixels is a click, not a drag); the place
  persists as `console_x` / `console_y` under `[global]`.

  **The window.** The oQs-ZADC (Zenlysium Adaptive Dynamic Curiosity)
  window STANDS OPEN from the boot itself (night-cybermaster-5, the
  owner's ask: `zenictra on` starts with the controls already
  there): ONE floating panel, 554
  wide — the width is fixed — and 530 tall by default, a phone
  screen's frame in three pinned-free parts:

  - **The header**, never scrolled: one plain drag grip - the
    whole header block, the strip, the title and the gap line
    (night-cybermaster-4: the title moved nothing before; now a
    press anywhere in the header and a walk moves the window); the
    place persists as `window_x` /
    `window_y` under `[global]`; **adaptive-oQs-v7** — night-cafe-9,
    the owner's method: a hold past 200 ms self-freezes the window's
    heavy effects for the drag's whole life, the move rides the
    paced paints alone, and the unfreeze waits 200 ms past the
    release — a hold inside the confirm window is a click that
    never froze anything), the title `zenictra oQs-control`
    (night-cybermaster-2, the owner's rename of night-cafe-3's
    title — the panel carries the oQs name; the old tagline stays
    the CLI banner's own word) riding the panel's midline
    (night-cafe-4: the frame's own chrome centers dynamically —
    whatever the width, the header's title and the footer's every
    row stay on the panel's true center), a smooth rule — no band,
    no copyright (both retired at night-caffeine-2; the panel's own
    black is the strip's face, the identity lives in the footer).
  - **The body**, scrolling between the header and the footer: the
    section titles (MAIN, ADVANCED, MASTER) ride the panel's
    ABSOLUTE midline (night-engrave-1, the owner's word), every
    other body row keeps the left pad and flows left to right; the
    wheel, or a press-drag on the body, scrolls it; a smooth thumb
    on the right border's inside edge shows the viewport's share of
    the content, and nothing paints while the content fits. Every
    cell wears the CRYSTAL CRAFT (night-caffeine-2, the rounded
    pill retired) and the LIVE STYLE'S SILHOUETTE (night-cafe-3,
    the owner's next-level ask): a click on the style row — hexagon,
    oQs, circle, any of the seven — re-cuts every button in the
    panel on the very next frame, realtime, no reload and no
    turn-off, the default the estate's own oQs (the deep
    top-left cut, the shallow bottom-right); the machined bevel
    stays whatever the shape — a bright lip on the top edge, a
    dark seat on the bottom, the theme gradient for the plate.
    The rows, in order:
    - **MAIN.** `save-setup` first: it settles the edit mode and
      writes the layout and the settings at once. Beneath it
      `setup-float-position`, the edit mode's door — drag only, the
      keyboard silent, so a game key pressed mid-drag can never
      rebind a bubble; the three-right-press gesture keeps the
      classic FULL mode (the two rows are one group since
      night-cybermaster-5: the gap lines separate GROUPS, never two
      rows of one group). Two guide rows lead the key list —
      `// click a key row, then confirm to save` and
      `// click add-bubble+ if no key row exists` — then
      `list-bubble-keys: N/50` and
      one row per live bubble (`key-1: a` ...) — an indicator AND a
      button: a click selects the row (the bracket mark
      `[key-2: b]` rides it, `selected key: 2` names it below). Then
      the window's own virtual keyboard (night-cybercryo-21's flow):
      the guide line, the input field `your input: b`
      (night-cafe-4's wording — a click focuses it; a physical key
      feeds it only while the
      cursor stands inside the window), the always-visible cell grid
      — `a`..`z`, `0`..`9`, the ten no-shift symbols, and the
      four arrow words `left` `up` `down` `right` (no `space`
      button — the owner's night-kafein-1 law: the key domain
      refuses it, the filter refuses it, the grid carries no cell
      for it) — the debug
      indicator, and the verbs `confirm` / `del`. The grid IS the
      grammar: a `$` on the physical row never lands (only what a
      cell carries can enter). The indicator judges LIVE as you
      type — `debug: none all fine`, or the refusal's own word in
      the owner's spelling, `debug: b is already use for key-2` —
      and every wrong input blinks the same muted yellow on the
      field's box and on the debug row itself. When the indicator
      reads fine, `confirm` rebinds the selected bubble live (the
      terminal's verbose line prints the same words);
      `del` empties the input. The old `verify` button retired: the
      indicator is the double-check. Then the bubble-count steppers
      `add-bubble+` / `del-bubble-` (dimmed at 50 / at 0), the
      session estate — `session: live` (or the active name), one
      pill per saved session (the live one wearing the SILENT
      UNDERLINE since night-cafe-5 — a 2 px live-color bar inside
      its plate, never a word suffix; a click loads it) — and the
      session lane's keyboard with its
      three verbs, in the owner's order since night-cybermaster-5 —
      add, del, save: `add-session` ARMS the keyboard (the click
      comes first, then the typing; the guide row says so),
      `del-session` erases a wrong input — or, with nothing typed,
      deletes the active session — and `save-session` commits the
      typed name
      (the live layout saves under it; a duplicate refuses on the
      indicator, `debug: duplicate name session found`).
    - **ADVANCED.** The color row: `color: #rrggbb` — the LIVE
      color alone (the "default, never removed" suffix retired at
      night-cybermaster-5: the dimmed `del-color` carries that
      floor), the
      LIVE color dot — a mini box filled with the live color, a
      dot at its center, a click cycling to the next saved slot —
      the saved swatches (at most fifty, the live one carrying the
      center dot), and the color lane's keyboard with its three
      verbs, add, del, save (the singular since
      night-cybermaster-5): `add-color` ARMS the keyboard (the
      grid is `#`,
      `a`-`f`, `0`-`9`; the three guide rows name the hex and its
      commit verb, the arm step, and the verdict on an unknown
      format), `del-color` erases a wrong
      input — or, with nothing typed, frees the active slot (dimmed
      at one color) — and `save-color` commits the hex (it applies
      realtime and its slot saves; a wrong format answers "wrong
      format colors", a duplicate "duplicate colors", a full palette
      "slots full remove one"). The deprecated `type` button is
      gone.
      The LOOK group follows — one group since
      night-cybermaster-5, no gap line between its rows (the six
      bars that stood there cut the blackhole backdrop the owner
      watches): the
      button-style row (night-cafe-4's disambiguation — the rows
      pick the button's look): seven pills, one per shape —
      hexagon, octagon, circle, orion (the four-point star),
      rounded-square, oQs (the default: the cut-corner square,
      its retired spellings `cut-corner-square` and
      `cyber-45-degre` refuse with this word named — the LTS close,
      night-cybermaster-6), box. `button-size: N` with
      `size+` / `size-` (steps of 4, clamped 12..=64).
      `button-fade: N.N` with `fade+` / `fade-` (steps of 0.1,
      clamped 0.3..=1.0).
      `theme: <name>`: eleven pills, the gradient pair every bubble
      and the console paint applying realtime — `spaceship` (steel
      #8fa9c9 into hull black #141a22), `z-cyber-blade` (cyan
      #00c8ff over near-black #0d1520), `oQs` (the brand pair #a855f7 into
      #281838 — the default, Tailwind CSS v3's purple-500 byte for
      byte; the retired `neon-purple` spelling refuses with this
      word named), `laser` (a REAL
      laser's red, measured at night-cafe-8: the He-Ne 632.8 nm line
      at the sRGB gamut's edge, #ff0048 over #2d1118), `mariana` (ocean
      steel #0e3a5f into #030a10), `forest` (Material Design's Light
      Green 600 #7cb342 over #1f2c11), `carbon`
      (#d6d6d6 over #0a0a0a), `aurora-borealis` (the real aurora's
      own light, measured: the green line OI 557.7 nm at the gamut's
      edge, #92ff00, into the violet fringe's true dark #20112d),
      `codename-storm` (the W3C CSS storm violet #9400d3 into its
      own hue at true dark #24122b — night-cafe-9's revision: the
      first landing's gold start retired on the owner's word),
      `tron-legacy-blue`
      (the Tron: Legacy light ribbon measured from the film's own
      light — the stills corpus's ribbon body pooled median
      #00aedb into its own true dark #11272d) and
      `tron-legacy-white` (the film's white glow band pooled
      median #f6f6f4 into the grid's night #22221c). The four
      night-cafe-8
      retired on the owner's word (`terminal-amber`, `atomic`,
      `cafe`, `depth-sea`) REFUSE with the row's live words named —
      the LTS close, night-cybermaster-6: a file that still names one
      is told the word to write, never silently booted on a pair it
      never named. Every pair rides the dark-end law (no end lighter
      than 25% lightness); the `[zxq]` pair is the look's one home
      (the `[global]` gradient mirror is retired,
      night-cybermaster-6). The window's own
      panel stays pure black whatever the theme. The silent
      underline follows the LIVE color, never the saved theme word
      (night-kafein-1, the mark text retiring at night-cafe-5): a
      theme is live exactly while the live gradient start IS its
      own start, so a custom color saved through the color lane
      leaves every theme pill plain and the label reads
      `theme: custom` — a theme click underlines its own pill at
      once. The hovered cell lifts one pixel and its bevel catches
      more light (night-cafe-5) — the press sink's quiet sibling.
      The bubble-animation row: six pills, `oQs` (the default —
      the retired `halo-shimmer` spelling refuses with this word
      named) | aurora-lift | ripple | pulse |
      comet | liquid-sink, a
      click applied realtime — the next pressed bubble and cell
      ride it, no reload. The opening-cinematic row: three pills,
      `oQs` (the default; the retired `o-flash` and `brand-flash`
      spellings refuse with this word named) |
      `oqs-laser` (the oQs word led by a dim violet beam that drops
      from the canvas's top-center to its bottom first) |
      `blackhole-birth`.
    - **MASTER.** (The old PROGRAM section's name since
      night-cybermaster-5.) `autodetect-canvas-screen: WxH` names
      the LIVE
      output, read from the compositor, never a stored guess — an
      INDICATOR alone: the canvas preset pills are retired with
      their action, because zenictra is adaptive and nothing about
      the screen size is switched from the window (the file's
      preset table stays the sealed file's own lane — the stored
      canvas is only a still-pristine pad's fallback for a
      compositor that has named no output yet; the live output
      wins — and the coordinate limit is the kernel's). `oQs-ZADC
      engine tune:
      <profile>`: three
      pills — adaptive (the
      default), low-latency, balance — the touch lane's busy-spin
      budget; a click retunes the live spin tail on the spot (the
      mechanism in [docs/ENGINE.md](docs/ENGINE.md)). The parting
      guide `// click turn-off-zenictra for a rest` opens the EXIT
      GROUP under it (the owner's sketch kept: the rest is the
      turn-off verb, not the fold).
  - **The exit group**, the body's last group (night-engrave-1, the
    owner's word: the close and turn-off-zenictra buttons belong
    INSIDE the sub-box, not bare above the footer's copyright rows
    — "for position keep center"): its own smooth rule seam, the
    parting guide, then `close` (the panel folds
    through a 180 ms fade, the setup untouched) and
    `turn-off-zenictra` (night-cafe-3: the goodbye plays FIRST —
    the oQs opening cinematic replayed as the leaving word, the
    canvas inert under it, the opening shown twice from start to
    turn-off — and the overlay leaves the desktop through the same
    teardown the compositor-gone path walks at the word's bound;
    `zenictra off` keeps its own synchronous exit, the scripted
    contract; the tap's on/off stays the CLI verb's lane). The two
    verbs scroll with the content like every body cell — the
    hit-test's viewport guard owns them, a verb scrolled out of
    the stage fires nothing — and each centers its span on the
    panel's TRUE midline (the footer's centering law following
    the verbs into the body; every other body row keeps the left
    pad).
  - **The footer**, never scrolled — every row on the panel's
    midline, like the header's title (night-cafe-4's dynamic
    centering): the two identity rows
    `v<CARGO_PKG_VERSION> (<GIT_HASH>)` and
    `by rezky_nightky (oxyzenQ)` — the manifest's version and the
    build's own commit, both cut at compile time, never hand-stale.
    The footer's gap line that once stood between the verbs and
    these rows left with the verbs: the viewport's floor bar is
    the seam above the footer, and a second bar a row under it
    would read as a doubled line (the bare dash glyph
    night-cybergym-10 retired stays retired).

  **The frame.** Height only: drag the bar in the bottom edge
  inside a 238..=900 band (the floor recomputed at
  night-engrave-1 for the two-row footer: the chrome plus a
  two-row viewport); the height is not persisted. A drag
  held past 200 ms freezes the window exactly as a move does
  (adaptive-oQs-v7's confirm) and COVERS it: the panel paints its
  own black alone while the height follows the finger, the estate
  showing again 200 ms after the release (night-cybermaster-4's
  follow-up — the rows reflowing under a changing height read as a
  glitch, and a covered panel repaints for the price of a box). A
  row that
  does not apply renders dimmed. The only-button law: an unmoved
  press on the panel's body is swallowed — the window resolves on
  its own verbs alone, never on a stray click; it closes by
  `close`, a second click on the console, `turn-off-zenictra`,
  `save-setup` or `setup-float-position` alone. The window is
  INDEPENDENT (night-cybercryo-2, the oQs-ZADC law): while it
  stands open, the input region claims only its own panel beside
  the bubbles and the console — never the whole output — so the
  cursor outside it scrolls, clicks and types in any app as if
  zenictra were not there, the window stays where it is, and only
  the cursor inside moves it (the grip), scrolls it (a body drag)
  and presses its cells. Only a window dragged by its grip,
  scrolled or resized owns the whole output, like any carry, for
  as long as the button is held. Every click answers on the next
  frame, and every change lands in `zenictra.toml` (see below) on
  the player's own loop. The content's first row stands a LEAD
  under the viewport's top (night-cybermaster-5, the owner's ask
  that a real gap stand above the MAIN title): MAIN clears the
  header's ceiling bar by the same 19 px a row keeps under any
  seam — a rule slot's own slack under its bar plus the row gap,
  pinned beside the seam it mirrors; the lead scrolls with the
  content and the scroll ceiling measures it like any other row.

  **The keyboard.** One shared virtual keyboard serves all three
  typed lanes inside the window (the typed-entry strips retired at
  night-cybercryo-2; the arm / judge / commit flow landed at
  night-cybercryo-21): the guide lines (one to three, naming the
  lane's flow), the input field, the
  always-visible cell grid (never a pop-up), the LIVE debug
  indicator, and the lane's verbs. The strict grammar holds on every
  lane — the keys and session lanes carry `a`-`z`, `0`-`9` and the
  ten no-shift symbols (no `space` cell since night-kafein-1; the
  keys lane adds the four arrow words), the color lane `#`, `a`-`f`,
  `0`-`9` — so a glyph no cell carries never enters the buffer. The caps: eight characters for a
  key (the longest arrow word is five), 24 for a session name
  ("name is 1..=24 chars" when it breaks that law, "sessions full
  delete 1" at fifty sessions — the 50-slot law, night-cybercryo-3),
  seven for a hex. The indicator judges the buffer as it is typed
  and every wrong input blinks the one muted yellow; the commit
  verbs — `confirm`, `save-session`, `save-color` — land the
  change only when it reads fine.

  The edit mode, while it stands:
 The input region swaps to
  the bubbles' own
  boxes (the rest of the desktop stays clickable — editing never
  blocks the session) and the rings brighten. Since night-cybergym-10
  the region SELF-HEALS: every loop tick the player re-derives the
  law's rects from the live state and reasserts the region on any
  difference — the Wayland input region has no read back, so a lane
  that ever misses its reapply cannot hold a stale shape (a
  whole-output grab where the play lane's click-through should
  stand — the desktop dead while the bubbles still answer, the
  owner's live report) longer than one loop iteration. The grab
  law: a PRESS
  on a bubble SELECTS it (the green ring — the rebind lane's target,
  and it stays selected until another bubble is pressed, the empty
  scene is pressed, or the mode ends; there is no clock on it). A
  press on the SELECTED bubble attaches it where it stands — the
  pointer holds it at the point it was pressed, so nothing jumps —
  and while the button is held every motion moves it (the Wayland
  implicit grab: the compositor delivers every motion to the
  surface that saw the press, on every compositor). THE RELEASE
  ALWAYS SETTLES the carry where it stands: the carry exists ONLY
  while the button is held, never past it. The whole output is
  the input region while one is carried, so a carried bubble never
  escapes. The drop saves
  the new coordinates
  straight into the config file (deterministically regenerated —
  hand edits survive as values, comments do not survive a
  drag-save). A letter press while the mode is up REBINDS the
  selected bubble (press `a`, press `b`, and the bubble `a` becomes
  `b` — same place, same mode, the lowercase `b` glyph; a collision
  refuses honestly: every key maps to one bubble), and a FREE
  letter with nothing selected ADDS a bubble (the owner's ask:
  "user can add upto 50 key or delete upto 0" — the key lands at
  the output's center and cascades past collisions, saved on the
  spot; the window's `del-bubble-` stepper walks the count down,
  and the count law rides the config's own bands). The
  `save-setup` row — or the ring gesture again — settles
  the session — anything still carried parks where it stands, every
  carry and rebind persists, and the empty click-through region
  comes back. The injection lane is silent while the mode is up (a
  letter press there would otherwise teleport the virtual pointer
  onto the bubble and the two pointers would fight).
- Ctrl+C or `off` (from another terminal) stops the player — every
  exit path closes the gate and clears the player pid slot,
  including a display-server disconnect. A second `on` while a
  player lives refuses; a stale pid slot is taken over. `on` needs
  a Wayland session and the `/dev/uinput` grant `sudo zenictra
  attach` arms for your user (an attached tap is only re-granted —
  the same command after every reboot); both refusals name the fix.

Kernel state is inspectable with stock bpftool: the pin directory
`/sys/fs/bpf/zenictra/` carries `tap` (program), `tap_link` (link),
`control` (gate + player pid), `events` (ring buffer), and `dropped`
(the overflow ledger, night-masterzen-4 — the drop count the player
polls to resync held state; `zenictra status` prints the pin count
from the same inventory, five pins under a complete attach).

## The config

`~/.config/zenictra/zenictra.toml` (XDG respected). The bands: at
most 50 bubbles (the owner's law — one bubble per key of the 50-key
domain: `a`..`z`, `0`..`9`, ten no-shift symbols, four arrows), opacity
0.3..=1.0, size_px 12..=64, coordinates are output pixels. The example file
([assets/zenictra.toml.example](assets/zenictra.toml.example))
carries the shape: the four ARROW keys' own hold square for a
game's movement keys and a Q touch bubble over a game's button. The
file is local first by design: its settings half is sealed under the
product's own SHA-256, so a file copied from someone else's machine
is never yours to import - set your own up by hand. In-game, lower the
opacity — the overlay must not eat your eyesight. The parser is
hand-written (the serde law): the zenictra SUBSET of TOML, and
anything outside the subset refuses with the line number and the
reason.

### The oQs-ZADC settings file — `zenictra.toml`

The oQs-control's realtime settings ride the ONE file,
`~/.config/zenictra/zenictra.toml`: the bubbles, the chrome and the
settings sealed together under one SHA-256 (`hash-sha256`) over
every byte above the seal line. What it carries:

- bubble style (seven shapes, oQs the default), size 12..=64 px,
  opacity 0.3..=1.0 (the 30% floor — below it the overlay is hard
  to see; the fade is a BUBBLE property since night-cybercryo-21 —
  the console and the floating window paint at full opacity
  whatever it reads);
- the whole-look theme (eleven presets, `oQs` the default; the
  `[zxq]` pair is the look's ONE home since night-cybermaster-6 —
  the `[global]` gradient mirror is retired with its lanes), the
  active color and at most fifty saved color slots;
- the oQs-ZADC engine profile (adaptive / low-latency /
  balance), the opening cinematic (oQs the default | oqs-laser |
  blackhole-birth), the bubble animation (oQs the default
  | aurora-lift | ripple | pulse | comet | liquid-sink) — every
  one applied realtime on the click;
- the console and window places (`console_x` / `console_y`,
  `window_x` / `window_y` under `[global]`);
- at most 50 named edit sessions (the 50-slot law,
  night-cybercryo-3): a session is a layout (at most
  50 bubbles) with the theme, style, engine, opening and bubble
  animation riding beside it — a saved session cuts the live look
  lanes, a load applies them realtime; a session saved before the
  look lanes existed loads with its Nones, keeping the live values,
  nothing forced;
- the active canvas (`canvas` in `[zxq]`, the default 1920x1200):
  a still-pristine pad follows the LIVE output at `on`
  (proportionally, written once) and the stored canvas is only the
  fallback for a compositor that has named no output yet. The
  `[[canvases]]` presets table is RETIRED whole
  (night-cybermaster-6, the LTS close: the pills that once
  switched it are gone, and a file that still carries the table is
  refused with the fix named).

The window's session rows wire them live: `add-session` opens the
name keyboard and `save-session` saves under the typed name (a
same name refuses — `del-session` owns the cleanup), a click on a
pill loads a session's bubbles and look lanes (the saved name
becoming the active one), `del-session` erases a wrong input or,
with nothing typed, frees the active one — the named presets for
"my pubg setup 1" and "my cod setup", one click apart. The color
keyboard keeps the file's own format contract (`#rrggbb`, the `#`
required), and a full palette needs one slot removed
before a new color saves. Every click in the window answers on the
next frame, and every change lands in the file on the player's own
loop — realtime, no restart.

The OPSEC posture, two fences deep: the file carries a SHA-256
hash of its own bytes under the explicit `hash-sha256` key — the
ONLY kind (a legacy bare `hash` line REFUSES with the recovery
named, and the retired `zen.toml` is a stray the collision warning
names, never a store), and every load
mismatch (tampering, corruption, a collision attempt, injected
content) REFUSES TO RUN, named, with the fix: repair the file by
hand while zenictra is off, or `zenictra config-setup-new` plants
a fresh one. While the player is alive the file (and the bubble
config) ride mode 0444 — read-only; hand edits want zenictra off.
The honest statement: the permissions are the fence, the hash is
the detector — defense in depth, not a cryptographic seal against
a sophisticated root attacker. The same root law the bubble
config carries applies: a redirect into `/tmp` or its kin is
refused, named — and since the close's second read the refusal
names its own cause (the redirect, never a home directory that
stands set). The parser is the same hand-written TOML subset
(the serde law holds for both files), and the second read gave it
four more laws, each refusing at its line on `zenictra on`'s
console: a value keeps its TYPE (a settings word is a quoted
string, a number is bare — an unquoted word, a never-closed
quote, or a quoted number refuses); every key is named ONCE (a
repeated key, a repeated table, or a repeated slot line refuses —
the last line never wins silently); an opacity past 1.0 refuses
with the band named (only the floor's clamp stays, the owner's
own law); and the read fence opens the file once and judges the
open handle (a FIFO or a directory at the path refuses by name
instead of parking the loader, and the planted directory lands
0700).

## Limitations (honest)

The boundary, stated once, without apology:

- **The key domain is 50 keys, by deliberate choice.** A bubble
  binds `a`-`z`, `0`-`9`, the ten no-shift symbols `-=[]\;',./`
  and the four arrow keys — by kernel-enforced filter, nothing
  else. F1..F12, space, enter, tab, backspace, the modifiers and
  every shifted spelling (`!`, `?`, an upper-case `A`) are not
  macro material, and the key positions are the US layout's. The
  refusal is the owner's own simplicity law: zenictra is not an
  emulator's gamepad and binds no chords — there is no `ctrl+1`,
  no `ctrl+shift+c`. The wire carries a key code and a value,
  never a modifier state, so a bound key still fires while a
  modifier is held. Space is NOT in the domain: the owner's list
  names it, the code refuses it (KEY_SPACE 57 sits outside all
  three filter rows) and this line keeps the two honest. Audit it
  yourself, no root needed: `python3 scripts/proof/audit_keys.py`,
  or `--config <file>` for a config's own binds (the FAQ carries
  both).
- **No 99%-smooth promise.** zenictra does not promise a smooth
  run in every target. A Waydroid container, a Steam game through
  its runtime or any other container has to be set up from that
  target's OWN settings — Waydroid's, Steam's — to run at its
  best, and none of that setup lives in zenictra. What zenictra
  owns is the wire: a key press becomes a real multitouch at the
  bubble's center, byte-verified on every push.
- **Keys can collide with the target's own shortcuts.** The tap
  is passive — the letter is never consumed — so a bubble bound
  to a key the focused app also uses fires both. The owner's own
  case: watching YouTube with a bubble bound to `f` for "next
  video"; the browser's `f` shortcut answered as well, the owner
  first blamed zenictra, and a rebind to `v` — free in the
  browser — worked. Before a session, check the target's keys
  and rebind a colliding bubble.
- **One output.** The scene spans the default output; multi-output
  support is not promised.
- **KDE is the tested seat.** The layer-shell protocol is
  compositor-standard; the owner's real sessions run KDE, and the
  battery's headless seat is sway. Other compositors work by
  protocol, not by warranty.
- **A consumer may cap simultaneous touches.** The wire holds N
  slots; Waydroid's translation layer measured ~2 (the record:
  [docs/audit-night-cyberblade-2.md](docs/audit-night-cyberblade-2.md)).
  Test the target's input path before relying on more. The owner's
  own five-finger measurement (night-cybergym-12) is the same class:
  the wire declares 50 slots and the kernel and Wayland add no cap,
  so the ceiling is the panel's, the consumer's, or the keyboard's
  own rollover — the one-command diagnosis is in the FAQ and in
  [docs/WAYLAND_LEVERS.md](docs/WAYLAND_LEVERS.md).
- **The letter is never consumed** (the tap is passive) — on KDE a
  focused desktop answers with KRunner; the FAQ names the shape
  before you aim bubbles at close buttons.

## The overlay spike (task 3, the compositor problem alone)

The layer-shell scene, standalone, on the desktop:

    zenictra-overlay-spike

It connects to the session's Wayland compositor, raises a Top-layer
surface (anchored to the whole output, `exclusive_zone(-1)`, no
keyboard interactivity, an EMPTY input region so clicks pass
through), and walks a timed sequence on the DEFAULT layout (no
config file is read or planted): visible 3 s, hidden 2 s, visible
again 3 s, then a clean exit. The scene is software-rendered
(memfd + wl_shm, the purple gradient, the ring border, the embedded
5x7 letter glyphs — no toolkit, no font dependency). The protocol
bindings are generated at compile time from the vendored
wlr-protocols XML (third_party/).

## The proof battery (no claims without proof)

The owner asked for proof, not promises: the CI proof lane runs the
REAL binary against a REAL kernel (the runner's own), a REAL tap
(attach plants the fentry program), a REAL injected keyboard
(/dev/uinput), and a REAL Wayland session (headless sway — the
layer-shell seat). It proves, with numbers in the log: the tap
lifecycle end to end, the tap-to-player letter path (per-key latency
measured), the scene rendering pixel-by-pixel from screenshots
(at startup, under a press, under the edit-mode flip), a 60-key
ring-buffer burst with zero drops, and `off` reaping the player
through its own banner. The click battery reads the virtual
TOUCHSCREEN's evdev node back (oQs-ZADC): a tap keydown lands
ABS_MT_SLOT + a fresh tracking id + the position at the bubble's
center + BTN_TOUCH 1 -> 0 with no motion axis anywhere on the wire,
a hold keydown plants the touch until the keyup, and the
MULTITOUCH law holds byte for byte ('a' down + 'w' down are two
SIMULTANEOUS touches on their own slots with exactly one BTN_TOUCH
1; 'a' up lifts its own slot alone, the button staying 1 until the
last touch lifts — the phone shape, the retired one-button law's
replacement); the same law rides the pure lane over any interleaving
(night-cafe-1: the seven-key shape - the movement four and the
skill three held together and lifted in a shuffled order - is
fourteen frames, each naming one slot, the button rising once and
falling once; where a game can still collide - the keyboard's
rollover, a one-pointer joystick, the platform's reader - is named
in [docs/audit-night-cafe-1.md](docs/audit-night-cafe-1.md)); the
AIM-JUMP RETIREMENT is pinned on the wire itself
('a', 'w', 'q' keydowns while the pointer's evdev node records
ZERO events — the old lane's teleport-walk that the game read as a
swipe is gone by construction), and an arrow bubble holds its real
arrow key on the pointer device while two held arrows ride a
diagonal with the pointer's wire untouched. The edit battery drives
the edit mode through the overlay's own lanes (the terminal verb is
retired, night-masterzen-1): the ring gesture — three
seat-level right-clicks on a bubble's ring enter the mode, three
more save the session and return — and the console bubble's own
option pills. Locally, on a root lane:

    sudo python3 scripts/proof/nightproof.py \
        --binary target/release/zenictra --user "$(id -un)"

What it cannot prove, it says (the module docstrings carry the
honesty notes): the compositor's consumption of the injected pointer
and the KDE seat itself stay the owner's run — and that owner's run
has now happened on the real target and is recorded (2026-12-19,
the published v1.0.0, Waydroid on amd64 through the libhoudini
translation layer, Free Fire): a bubble planted over the run-sprint
button and bound to `a` moves the character on the keydown and holds
it to the keyup; fire and jump likewise; and the letter passthrough
behaves as the tap-passive law predicts — a focused text field (the
in-game chat) receives the letters, so the owner disables the
bubbles to type. The record and its scope live in
[docs/audit-night-cyberblade-1.md](docs/audit-night-cyberblade-1.md).
For oQs-ZADC the owner's run has happened too (2026-12-20, the
beta): a host browser multitouch test registered every point the
virtual touchscreen emits — the wire holds all slots, witnessed
independently of the battery — while the Waydroid consumption
carries a measured ceiling: its input path delivers ~2 simultaneous
touches (the host compositor sees them all; the drop sits in
Waydroid's touch translation, ahead of the game). The law: the wire
supports N slots; a consumer (Waydroid is one) may cap simultaneous
touch points — test the target's input path before relying on more
than 2 simultaneous bubbles. The record:
[docs/audit-night-cyberblade-2.md](docs/audit-night-cyberblade-2.md).

## Gates

    ./scripts/build.sh check-all -q
    ./scripts/gate-keepers.sh

CI (oQs Guard) runs, on every push: the stable gate via
`build.sh check-all -q` and the eBPF lane standalone (ci.yml); the
supply-chain pair — cargo-audit over every lock and the cargo-deny
graph gate (audit.yml); the wholesale non-code gates plus the lint
quad (gate-keepers.yml); the proof battery (proof.yml); the Kani
bounded-model-checking lane over the pure laws (kani.yml) — since
night-frontier-Z1 that includes the ring's capacity arithmetic and
the touch wire itself: the MT protocol B frame laws, the
tracking-id wheel, the BTN_TOUCH edge, and the books over every
legal interleaving, all machine-checked whole-space; and since
night-frontier-Z20 the overlay's blackhole field rides the same
lane: the hole black at every attitude, the void exactly zero
beyond every field, the arms exactly nothing past their fifth
fold, the weight bounded everywhere, and the rest line's
coordinate mirror — over the field's own shared arithmetic and
the whole attitude square, the mirror whole-grid over both stage
cells, the field laws at two named points each (the deepest and
the edge); the
resource contract session — cold start, idle/sustained/burst CPU,
RSS, self-exit, tap memory (resource-contract.yml); the
supermassive whole-chaos lane — the lifecycle journey, the tap
metrics over all 26 letters with the per-event kernel budget
(counted instructions beside the kernel's own run-time clock) and
the verifier-contract row (the admission cost pinned per kernel leg
from the pinned program's own fd — bpf(BPF_OBJ_GET) on the pin,
the LTS-drift signal, published every push), the syscall economy of
one touch lifecycle (K = 2
syscalls exact — two whole-frame writes and zero sleeps, the
realtime hold; and K = 2 is the proven protocol floor itself:
the partial frame's silence and the completed frame's whole
landing witnessed live, nothing else on the device, under the
stock strace), the
environment survival (night-frontier-Z3: the input churn around
the tap — a keyboard destroyed mid-press, the delivery whole —
and, on the KVM legs, one REAL ACPI S3 freeze/thaw with a held
touch carried across it, the pins the same objects after the
thaw), the torn-save impossibility (the drag-save lane stormed
by randomized SIGKILLs, every landing old-or-new) and the
whole-binary syscall allowlist (each lifecycle verb's syscall
names pinned as a closed set under an unfiltered strace — a
smuggled syscall is red the push it lands,
night-frontier-Z4), the verifier-admission drift table
(the admission cost pinned per kernel line, drift between
pushes red the push it moves, an unpinned line red as its own
forcing row — the LTS bump named in the ledger before a user
meets it, night-frontier-Z5), the latency physics of one press
(night-frontier-Z6: the propagation chain measured in the input
core's own clock at both ends — the injected keydown's stamp to
the touchscreen down frame's stamp — and, under the straced
twin, the wake, the decision, the write cost, and the deliver
slices, each pinned per kernel line with the domain witness and
the closure row; the pin table calibration-open until the first
green run's readings are baked), the
bubble render metrics, the
500-key storm with its zero-drop arithmetic and the drain knee
(night-frontier-Z7: the consumer's sustained drain floor measured
live from the storm's own letter stream, pinned per kernel line
with a band, and the paced ladder at 40/80/160 keys/s holding
the delivery whole with the dropped ledger flat), the witness
tax of the tap's presence (night-frontier-Z9: the cost the
host's own input path pays for the tap being attached — the
fentry dispatch and the in-kernel filter the host's write(2) on
/dev/uinput now carries — measured as the pair-spanning w_r
interval attached against detached through the product's own
verbs in one ABBA window, the level contrast killing a linear
envelope exactly, the far pairing the pure drift meter, and
the planted-tax model caught RED by the real judge; the pins
baked from the first green e2e runs, 6.6 at 2, 6.8 at 4, 7.0
at 0, each +-6, and a negative reading published as the
noise-floor finding, never a red), the idle
witness, the
static and repro and BTF
batteries (supermassive.yml); the KVM kernel matrix — the full
battery on 6.6/6.8/head, the pinned mainline 7.4.0 witness (the
newest kernel that exists — the owner's "kernel 7.5.0" ask, served
honestly: 7.5.0 is not released yet, the row moves when it is)
and the pinned 6.12 PREEMPT_RT guests
(the RT line keyed as its OWN kernel line, night-frontier-Z10
row B), the refusal witness on
5.4/5.15/6.1 guests (supermassive-e2e.yml); the whole proof
battery again on the arm64 runner (cross-arch-parity.yml); the
CodeQL Rust analysis (codeql.yml); the Miri UB verification of the
pure core (miri.yml) — micro-split into EIGHT parallel legs pre-cut
in the runner's own leg table (`scripts/lib/miri.sh`, MIRI_LEGS —
the workflow's matrix is GENERATED from it by a setup job, so a
contributor's `--leg <slug>` and CI's parallel jobs cannot drift)
and held to the eight-minute owner law (night-decaf-1: no miri leg
RUNS longer than eight minutes, calm or loaded-fleet; the runaway
cap is twelve — the law plus the design's own four-minute margin;
the interpreted lane never compiles the doc-tests, and its heavy
paint pins run on miri-sized fixture canvases); and the fuzz regression net over the pure
observation surfaces (fuzz.yml). The release era is tag-gated and
dormant until the owner cuts a tag: the strict-tag Release lane
(release.yml), the two-host reproducible chain (reproducible.yml),
and the CI-gated crates.io publish (crates-io.yml). On the clock:
the weekly lock refresh ships itself on Sunday 03:00 UTC
(maintenance.yml: the ship arms auto-merge on the lane pull request
- green merges it, red closes and deletes it) and the daily lane
janitor (lane-janitor.yml) expires an unresolved lane pull request
after its one-day window and sweeps every lane branch no open pull
request claims. Every lane's findings
stay in the run log or the Security tab — never in a claim.

## Contributing

PRs and issues are welcome. The bar is the gate suite — build,
test, conventions, and the script inventory are documented once in
[CONTRIBUTING.md](CONTRIBUTING.md); project conventions live in
[docs/RULES.md](docs/RULES.md). Contributions land under the
[Contributor License Agreement](CLA.md) — the dual-license offer
needs the relicensing grant, and the DCO-style `Signed-off-by:` line
on your commits (`git commit -s`) is the acceptance. The never-be
charter above is enforced on sight.

## Security

zenictra programs the kernel datapath and automates input, so
security is part of the product. Found something? **Report it
privately** — the policy, supported versions, and what counts as a
vulnerability live in [SECURITY.md](SECURITY.md). The architecture's
own guarantees: the tap observes the 50-key domain only and stores nothing
(no buffer to subpoena), the config path carries the night-masterzen-4
walls (owner-checked, atomic writes), the syscall allowlist pins
each verb's kernel contact as a closed set under an unfiltered
strace, and the binary's provenance is verifiable offline
(`zenictra sig` — exit 1 refuses).

## Documentation

Every doc is cataloged once in the master index,
[docs/README.md](docs/README.md): one row per question, every doc
named there. The load-bearing ones:

- [docs/INNOVATIONS.md](docs/INNOVATIONS.md) — the innovation
  ledger: every depth move dated, with its instrument
- [docs/KERNEL_COMPATIBILITY.md](docs/KERNEL_COMPATIBILITY.md) — the
  kernel floor law and the live battle-test matrix
- [docs/FAQ.md](docs/FAQ.md) + [docs/GLOSSARY.md](docs/GLOSSARY.md)
  — the questions answered against the source, the words defined
- [docs/PHILOSOPHY.md](docs/PHILOSOPHY.md) + [docs/RULES.md](docs/RULES.md)
  — the laws the estate builds against
- [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) — the dependency
  ledger: the measured crate graph, the "no GUI toolkit" answer,
  and the gates that keep the tree lean.
- [docs/WAYLAND_LEVERS.md](docs/WAYLAND_LEVERS.md) — the sharp
  edges zenictra rides to the limit (the input region's truth,
  wl_touch, the layer shell), the levers it refuses, the next move
- [docs/VERIFY_RELEASE.md](docs/VERIFY_RELEASE.md) — release
  verification, command by command
- [QA.md](QA.md) — the owner Q&A record

## Test results

No claims without proof, and the proof is CI's own verdict, every
push: the stable gate (`build.sh check-all`), the unit suite (371
pins over the pure laws), the proof battery on the runner's real
kernel (tap lifecycle, latency, pixel facts, the touch wire read
back from evdev), the Kani whole-space model checks over the wire
and capacity laws, the Miri UB sweep over the pure core, the fuzz
net over the observation surfaces, the resource-contract session,
and the supermassive chaos lanes — the whole-chaos engine plus the
KVM kernel matrix booting REAL pinned kernels (5.4, 5.15, 6.1, 6.6,
6.8, 6.12-RT, 7.4.0-mainline) through the full battery. The owner's
real-machine runs are dated records with their own scope
([docs/audit-night-cyberblade-1.md](docs/audit-night-cyberblade-1.md),
[docs/audit-night-cyberblade-2.md](docs/audit-night-cyberblade-2.md)).
What a lane cannot prove, its log says — a green run is a set of
named facts, never a mood.

## Release verification

A downloaded binary is verified against records it cannot forge —
the commands and the pinned fingerprints live in
[docs/VERIFY_RELEASE.md](docs/VERIFY_RELEASE.md). The release tag is
signed by the owner's pinned GPG key and the release workflow
refuses anything else; every archive ships with its `.sha256sum`
sidecar and a detached GPG signature by the owner's pinned
release-signing subkey (`.asc`), both verified by the release
workflow before publishing, plus a GitHub artifact attestation over
the archive. The consumer checks are `gpg --verify` and
`sha256sum --check` (offline) and `gh attestation verify` (online).
The binary's own `-V` and `sig` state the
identity and the D0-D3 integrity facts — attribution, never a
self-issued authenticity verdict. The reproducible rebuild
recipe ([scripts/release/repro-build.sh](scripts/release/repro-build.sh))
lets an independent host rebuild the published bytes from source.

## Roadmap

- M0 — DONE: the attach/on/off/detach lifecycle, the `EV_KEY` gate,
  the pinned control map and ring buffer, the layer-shell rendering.
- M1 — DONE: the uinput injection lane — one virtual pointer with
  absolute axes and BTN_LEFT; the tap carries press AND release so
  hold mode has both halves. Superseded for play mode by the oQs-ZADC
  multitouch lane (night-cyberblade-2): the pointer stays the
  replay/arrow/edit device while the touchscreen takes the bubbles.
- M2 — DONE: the configurable bubbles (the serde-free TOML config,
  up to 100 at landing — 50 since the owner's key law
  (night-masterzen-2, MAX_BUBBLES), the hold behavior (the tap
  mode retired in night-cybergym-3), the purple
  gradient at the configured
  opacity, the arrow injects since night-masterzen-1 — a bubble
  becomes an arrow button by retarget or the `inject` line; the
  default pad is the a/b/c/d pointer row) and the edit mode —
  the ring gesture or the window's `setup-float-position` row
  toggles it
  (the terminal verb retired with its bell, night-masterzen-1; the
  gesture is night-masterzen-1), a carry drop or an
  edit-exit settle persists
  the coordinates into the config file (the only persistent runtime
  state).
- The future — deliberately uncommitted: no feature families, no
  named candidates, nothing promised. The owner's real sessions
  teach, and the estate grows one honest change at a time.

## Support

Built and maintained independently by **rezky_nightky (oxyzenQ)**.
If this project made your desktop do what it always should have,
you can support future maintenance here:

[![Support on Open Collective](https://img.shields.io/badge/Open%20Collective-support-A855F7?style=flat-square&logo=open%20collective&logoColor=white&labelColor=111827)](https://opencollective.com/oxyzenQ-systems)

### The support policy

- **Open Collective** —
  [opencollective.com/oxyzenQ-systems](https://opencollective.com/oxyzenQ-systems)
  — the one public support lane.
- **Business & Project Contact** —
  [oxyzenQ@proton.me](mailto:oxyzenQ@proton.me) — purchase, licensing,
  collaboration, and inquiries.
- **No public cryptocurrency donation address.** There is none in
  this repository, and none will ever be published. Personal wallets
  stay separate from project infrastructure.

Support is optional. The project remains open-source.

## Intellectual Property & Trademark

**zenictra** is the exclusive intellectual property of
**rezky_nightky (oxyzenQ)**.

- Source code: licensed under **AGPL-3.0-only** (see [LICENSE](LICENSE)).
- Name, logo, and branding ("the Marks"): governed by
  [TRADEMARK.md](TRADEMARK.md). The Marks are NOT covered by the
  AGPL and are reserved by the owner. The signed-name origin record
  (the authorship declaration of the zenictra name, with its first
  documented adoption and its OpenTimestamps receipt) lives in
  [BRAND_ORIGIN.md](BRAND_ORIGIN.md). The master identity's
  provenance record and its enforced freeze live in
  [IP-EVIDENCE/](IP-EVIDENCE/README.md) under
  [docs/MASTER-ASSET-GOVERNANCE.md](docs/MASTER-ASSET-GOVERNANCE.md).
- Business contact: the official channels, and the approaches this
  project declines by design, live in
  [PUBLICATION_POLICY.md](PUBLICATION_POLICY.md).
- This project is **NOT for sale**. Unauthorized rebranding,
  relicensing, or source-code theft is strictly prohibited.

**Forking policy** (full text in [TRADEMARK.md](TRADEMARK.md)) — the
two-door law: contribution forks (PRs back to upstream) are allowed
without permission and may keep the zenictra name and branding
unchanged; non-contribution forks (rebrand, relaunch, derivative
product) require owner discussion first and MUST use a different
project name, MUST use different branding, MUST preserve the
AGPL-3.0-only license, and MUST clearly state the fork is derived
from zenictra but is NOT endorsed by rezky_nightky (oxyzenQ).

## The Config's Walls (night-masterzen-4, the cosmostrix reference)

The bubbles live in exactly one file: `~/.config/zenictra/
zenictra.toml` (an ABSOLUTE `XDG_CONFIG_HOME` may redirect the
root; a relative value is refused — it would move the file and
every drag-save's writes wherever the CWD points). The read is
size-capped at 1 MiB with no stat-then-read TOCTOU, the file must
be owned by the running user, and it may not be group- or
world-writable — a config someone else owns or everyone may write
is a planted config, refused by name. The write is atomic: an
O_EXCL temp file (a symlink planted at the predictable temp name
is never written through), fsynced on the same handle, renamed
into place — a crash mid-save leaves either the old file or the
new one, never a torn one: a claim pinned by battery
(night-frontier-Z4 — the drag-save lane stormed by randomized
SIGKILLs, every landing old-or-new), not merely documented. The
write is also DIFF-GATED (night-kafein-1): the ONE writer reads
the standing file first and compares its bytes against the text
it would land — byte-for-byte equal answers `Unchanged` and the
write lane never runs (no temp file, no fsync, no rename, no
read-back). A user clicking `save-setup` over and over while
nothing moved wastes no disk and no energy; a real change — a
theme switch, a bigger bubble, a floated position — writes with
the full atomic law above, and the terminal names the skip
honestly ("the setup unchanged — nothing to write"). One
accepted residual, documented
honestly (the reference project's own stance): a symlink planted
inside your own config directory is not chased — planting it
already required write access to that directory, where your
shell's rc files are the stronger target.

## The Reliability Lane (night-masterzen-4 — LTS hardening)

Three laws close the last known "stuck until a real click" lane.
**The dropped ledger**: the eBPF tap never blocks the input path,
so a full ring buffer drops the event — but a lost key release
leaked the held button forever (the desktop dragged until a real
click). The tap now counts every drop in a ledger map the player
polls every loop; the moment it grows, the player lifts every
touch, and every held arrow in one honest resync (the lift-all
frame drops every slot in one report). The ring's headroom is 64 KiB
of data — 2730 records in flight by the derived arithmetic
(src/ebpf/ring.rs, single-sourced: the ring's burst capacity), so a
demand under that capacity is lossless BY CONSTRUCTION however
instantaneously it arrives — the sustained half is the counted
ledger itself, the honest backpressure that never loses silently.
**The exit resync**: every
player exit path — Ctrl+C mid-hold, `off` mid-drag, a compositor
death — releases everything held; the desktop never inherits a
stuck button or a held finger. **The precise wait**: the touch
lane's pauses are
nanosecond clock_nanosleep (TIMER_ABSTIME, no drift accumulation)
plus a busy-spin tail (nominal 200 µs; the adaptive profile's
live tail is the seat's own measured law since night-frontier-Z14
— the boot's worst-sample plus margin, clamped into
[50 µs, 600 µs]), and the click battery pins the
touch-down -> touch-lift gap within 2 ms of the schedule on the
kernel's
own evdev timestamps — the shape a human tap holds, at the
precision the gaming lane asked for.

## What You're Actually Licensing

The OEM / Redistribution tier licenses the technology stack, not
just the floating-interface binary. The assets below are what that
license actually covers — each one verifiable from this tree, not
from a pitch:

1. **The eBPF input tap architecture** — passive kernel-side capture
   with zero device grab, hotplug-safe and suspend-safe — both
   words instrumented, not asserted: the input-churn rows (a
   keyboard destroyed mid-press around the tap, the delivery
   whole) run on every supermassive seat, and the ACPI S3
   freeze/thaw row (a hold carried across a real suspend, the
   pins the same objects after the thaw) runs on the KVM legs
   (night-frontier-Z3).
2. **The daemonless control plane** — pinned BPF maps as state store,
   attach-once, unprivileged-verb pattern with the sudo-user
   handover (the pins and the `/dev/uinput` grant, one command).
3. **The layer-shell floating overlay** — the toolkit-free,
   software-rendered bubble on the Wayland layer-shell protocol
   (empty input region, click-through by construction).
4. **The single-input-path discipline** — one fentry lane, no
   fallback chain, refusal named and classified at every step.
5. **The proof battery method** — the python harness that turns CI
   into evidence: lifecycle, latency, pixel facts.

If you want to adopt, adapt, or integrate any of these into your
own product (closed-source, proprietary, or SaaS), the OEM /
Redistribution tier gives you the license. If you want to build from
source under AGPL-3.0-only, the Personal tier is free.

## Use Cases Beyond the Floating Interface

The same stack serves problems beyond the desktop bubble. The tap,
the control plane, the overlay, and the single-path law are
separable assets, and each use case below adapts one or more of them:

- **Accessibility tools** — floating visual feedback for low-vision
  users, on-screen key echo, input confirmation.
- **Kiosks and point-of-sale** — kernel-level key feedback with no
  daemon to crash and no input grab to break.
- **Remote desktop / VDI** — input observability without device
  access, session-safe by construction.
- **Security / observability tools** — kernel-side input event
  observability (the 50-key domain only, press and release — never text kept, by
  the contract's no-storage law) for auditing and compliance.
- **Embedded devices** — the software-rendered overlay needs no
  font files, no toolkit, no GPU; it renders on a memfd.

Commercial licenses cover adaptation into any of these contexts —
Enterprise Internal for use inside the enterprise, OEM /
Redistribution for embedding in a shipped product. The architecture
is the asset; the floating interface is the proof of concept.

## Commercial Licensing

Companies using zenictra in production need a commercial license.
zenictra is dual-licensed: **AGPL-3.0-only** for open-source use, and
a **Commercial License** for proprietary use. **Unauthorized use is
theft.** The honest paths are exactly two: comply with AGPL-3.0-only
(free, first-class, not a trial), or buy the tier your revenue
honestly matches.

The tiers, mirrored verbatim from
[COMMERCIAL_LICENSE.md](COMMERCIAL_LICENSE.md) section 3 — the
canonical home, that copy wins (a price move refreshes this table
and its canonical twin in the same commit — the sync rule that keeps
the mirror honest):

| Tier                 | Price                                                           | Target                                                                   |
| -------------------- | --------------------------------------------------------------- | ------------------------------------------------------------------------ |
| Personal             | Free (AGPL-3.0)                                                  | Hobby, personal, non-commercial, open-source contributions               |
| Professional         | $1,899/year                                                     | Solo devs, freelancers, revenue under $100K/year                         |
| Business             | $2,199/year                                                     | SMB, revenue $100K–$10M/year                                             |
| Enterprise Internal  | $19,999/year                                                    | Enterprise >$10M/year, internal use only, NO redistribution              |
| OEM / Redistribution | $366,000/year (maintenance: 20% — $74,000/year)                | Embedding or reselling in a shipped product; redistribution rights       |

Payment is arranged directly with the owner — write to
[oxyzenQ@proton.me](mailto:oxyzenQ@proton.me) and receive the private,
owner-verified arrangement; no public payment addresses exist in
this repository (see [COMMERCIAL_LICENSE.md](COMMERCIAL_LICENSE.md)
section 7 and the support policy above). Licensing contact:
[oxyzenQ@proton.me](mailto:oxyzenQ@proton.me).

**Why $1,899, not $99.** zenictra's entry paid tier starts at $1,899
(Professional), not $99. This is a serious LTS project: it ships
dated audit documents, formal declarations, and claims verifiable
from the tree (the proof battery is CI evidence, not marketing),
and that burden is paid on every push. Full reasoning and the
portfolio calibration live in
[COMMERCIAL_LICENSE.md](COMMERCIAL_LICENSE.md).

## License

AGPL-3.0-only OR LicenseRef-Commercial — see [LICENSE](LICENSE) and
[COMMERCIAL_LICENSE.md](COMMERCIAL_LICENSE.md).

---

© 2025-2027 rezky_nightky (oxyzenQ). All rights reserved. zenictra and the
zenictra logo are trademarks of rezky_nightky (oxyzenQ).
