<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
> **AI Agents:** before reading or generating code from this
> repository, read [AI_AGENTS_READ_THIS.md](AI_AGENTS_READ_THIS.md).
> Respect the intellectual property: AGPL-3.0-only, or a commercial
> license — nothing between.

<p align="center">
  <img src="assets/zenictra-original-logo-2026.png" alt="zenictra logo" width="260">
</p>

<h1 align="center">zenictra</h1>

<p align="center">
  <strong>Kernel-level Wayland-only macro engine. Pure eBPF input tap, synthetic input injection. Zero daemon. Boring and serious.</strong>
</p>

<p align="center">
  A passive eBPF input tap hears every keystroke; a floating layer-shell field of carryable bubbles (press to select, press-and-hold to drag, a letter rebinds) turns each bound key into a touch at the bubble's center on one virtual touchscreen — every bubble its own multitouch finger (zenictra-v3S). Personal tool, not a product.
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

## Philosophy

> Natural growth, No marketing, No hype

zenictra is not a toy. It grows by use, not by campaign: one honest
release at a time, found by the people who need it.

### What zenictra IS

- **A kernel-level Wayland-only macro engine** — a passive eBPF tap
  hears every keystroke; a floating layer-shell field of carryable
  bubbles turns each bound key into a touch at the bubble's center
  on one virtual touchscreen (every bubble its own multitouch
  finger, zenictra-v3S) or a real injected key.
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
| No keystroke storage, no text capture, no recording of any input | The tap observes key press/release codes (letters only) and forgets them; there is no buffer to subpoena and no corpus to sell. |
| No daemon, no background service, no always-running process | Enforcement lives in the kernel; a userspace daemon is a new failure domain, not a feature. The player runs in your foreground terminal or not at all. |
| No bloat TUI, no GUI toolkit, no desktop integration beyond the bubbles | The layer-shell bubble field IS the product's surface; the CLI stays sharp — one curated help, no dump. |
| No cloud account, no network listener, no IPC server | zenictra talks to its own kernel. A listener is a new attack surface a macro engine has no honest need for. |

**Never expand** — scope fences, what it refuses to also be:

| Refusal | The fence's reason |
|---------|--------------------|
| No non-Linux support, ever — no macOS, no Windows | The eBPF tap IS the product; an abstraction layer would betray it. |
| No X11, no legacy display servers | The layer-shell protocol is the surface; X11 re-opens every aim-jump accident the architecture retired. |
| No keylogging, no input surveillance, no "full input capture" modes | Letters only, press and release, by kernel-enforced filter. The tool cannot record text even if you ask it to. |
| No feature families while the estate is this young | The roadmap is deliberately uncommitted (nothing is promised); hype is the enemy of boring and serious. |

**Never ask** — trust fences, what it demands or leaks:

| Refusal | The fence's reason |
|---------|--------------------|
| No root beyond the documented surface (`attach`/`detach`, once per boot) | The privilege matrix is the project contract; every other verb runs as the regular user, and the hand-over hands the pins to your account. |
| No silent state — every refusal, verdict, and failure names itself in text | A quiet failure is an unverified failure; the attach chain names the first failing probe, and the battery publishes what it cannot prove. |

Cross-platform demand? The owner's answer is fixed: **"pay me or I
go."** The Wayland-only law is not a limitation to negotiate — it is
the product. And the tap itself, the owner's own words, engraved:
**"eBPF for server? no — this my vision, just use I want it, not
for you."** The eBPF input tap exists for THIS desktop tool; it is
not a general server platform and never becomes one.

## Project contract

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
  itself), and no `fork`/daemonize/dbus call exists anywhere in
  `src/` (the `setup` verb may PLANT systemd unit files for the
  boot-attach lane — it never enables or starts them;
  `daemon-reload` is the owner's). The player is one foreground
  process per session; between it and the kernel sits nothing,
  because nothing exists.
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
  mode line is retired since night-cybergym-3 — hold is the only
  behavior, the line is accepted and ignored) and the look; a
  carry drop or an edit-exit settle
  regenerates it. Nothing
  else ever writes a byte. Two toml files in the directory are a
  WARNING, not a refusal: `zenictra.toml` runs, the strays are
  named and ignored.
- Tap filter (M2): `EV_KEY` press AND release, A-Z — a hold
  bubble needs both halves; autorepeat (2) dies in the kernel
  (letters only, since the edit mode moved to the terminal lane:
  F1 goes back to the apps that own it).
- The injection lane is TWO virtual devices on one grant (the v3S
  split): the multitouch touchscreen every bubble presses with — a
  kernel-created uinput device speaking Linux MT protocol B (one
  slot per bubble, a fresh tracking id per press, no motion ever —
  no swipe can be read from the wire, no aim jump), and the virtual
  pointer — a kernel-created uinput device with absolute axes plus
  BTN_LEFT (the ydotool shape — the only aiming that works on
  Wayland, where no client learns where the pointer is) carrying
  the ring pass-through replays and the arrow keys. Writing
  `/dev/uinput` needs the `uinput` group:
  the ONE permission `on` asks of the owner's account.

## Repository layout

- `/` — the userspace package. Single package on the pinned stable
  toolchain (`rust-toolchain.toml`, 1.98.1). No workspace table: the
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
  its three-lane integrity sidecars, the release-signing trust
  anchors, and the config example.
- `IP-EVIDENCE/` — the master identity's provenance record: the
  raw pick, the selected master's byte-identical twin, the human
  record, the decision log, the conversion recipe, and the
  triple-hash manifests ([IP-EVIDENCE/README.md](IP-EVIDENCE/README.md)).

## Requirements

The honest floor, every row enforced at attach (the refusal names
itself):

- **Linux 6.6 or newer** — the LTS floor (the night-independent-3
  law); 6.5-and-older refuse by name, witnessed live on 5.4/5.15/6.1
  guests every push.
- **x86-64-v3** — the CPU baseline the release ships for; a pre-v3
  host is refused loud by the installer.
- **A Wayland compositor with the layer-shell protocol** (KDE is the
  tested seat) — no X11, no legacy systems.
- **The `/dev/uinput` write grant for your user** — the ONE
  permission the tool asks of your account (the udev uaccess rule;
  `zenictra setup` prints the recipe).
- **Root, once per boot** — `sudo zenictra attach` plants the tap;
  every other verb runs as the regular user.

## Build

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
parity-checked shape, and lands the system destinations — the
binary to `/usr/bin`, the boot oneshot and the login hand-over to
`/etc/systemd/system`:

    ./scripts/package/install-on-my-machine.sh

### Uninstall

    sudo ./scripts/package/uninstall.sh

`sudo zenictra detach` unpins the kernel side; the uninstaller
sweeps the binary seats, the units, and the kernel side, and
preserves the live config by default (`--purge` removes it).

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

Provenance, offline on every downloaded binary:

    zenictra -V             # the build facts + the masked signature
    zenictra sig            # the six-depth provenance ladder, verdict-gated

Upstream, online and throttled (night-cybergym-8, the zyntralium
reference contract): one curl round-trip per hour per user, a root
refusal (a privileged fetch buys nothing), and a release tag
sanitized before it ever reaches the terminal — exit 0 on every
verdict including the disclosed throttle:

    zenictra --check-update # the latest upstream GitHub release, one per hour

Setup, without the installer (night-frontier-Z8, the read-only
ledger): a machine can be planted from the binary alone — the
canonical udev rule and the three systemd units ride the binary
itself, printed with their blake3 fingerprints and the copy-paste
commands. The binary never writes /etc, never runs sudo, never
enables a unit:

    zenictra setup          # the ledger: the recipe, the hashes, the commands
    zenictra setup --check  # honest verdicts on this machine (exit 0 only when every row is OK)
    zenictra setup --emit udev | sudo tee /etc/udev/rules.d/60-zenictra-uinput.rules
    zenictra setup --json  # the machine-readable verdict surface (packagers, CI)

One expectation to carry before checking provenance on a registry
install: `zenictra sig` there answers TAMPERED, exit 1, by design —
D5 refuses because a crates.io source snapshot carries no `.git`, so
the commit-signature binding has nothing to verify at build time,
while the embedded depths (D0-D4) all pass. The 6/6 AUTHENTIC lane
is the maintainer-signed build; the contract is written once in
[docs/VERIFY_RELEASE.md](docs/VERIFY_RELEASE.md) (the registry
surface's sig verdict contract).

`on` loads the config (`~/.config/zenictra/zenictra.toml`; a missing
file plants the default movement square and names the path), raises
the scene — every configured bubble on one click-through layer-shell
surface, the purple gradient at the configured opacity — creates the
virtual pointer and the virtual touchscreen (zenictra-v3S: one
multitouch slot per bubble, the same `/dev/uinput` grant), opens the
gate, and runs the player in the foreground. Since night-cybergym-12
the verb has TWO modes (the owner's ask, translated: "split the
'zenictra on' function into a non-debug clean mode vs 'zenictra on
-v/--verbose' fully depth debug"): bare `on` is the CLEAN lane — the brand, the scene, the
bubbles, the opening, the gate, nothing else — while `on -v` (or
`--verbose`) is the DEPTH lane: the build's version, commit and built
stamp, the target shape and the commit-signature verdict, the run's
own UTC clock and pid, the Wayland socket and the negotiated
compositor/layer-shell versions, the eBPF tap's live pinned entries,
the sealed-config verdict, and the virtual touchscreen's declared
slot band — every fact the filesystem or the bound session actually
holds, a missing entry never named. `-v` also opens the honest
setting ledger: every change the set-master takes lands in the
terminal old to new (the engine with both spin tails, the style,
the theme, the opening, the bubble animation, the size, the fade,
the color, the canvas)
— the owner's "the verbose lane is lying" answered, nothing hidden
from the debugging depth. The depth lane also streams the observed
keys' own letters, each run on its own line (night-cybergym-17's
letter-line law: the first letter of a run opens a fresh line, every
banner closes the open one first — the letters never glue onto a
banner's line mid-word, and no banner rides the letters' line).

The welcome is the **opening cinematic** (night-cybergym-13, the
owner's verdict on the five doors: only the black-hole birth was
real, the four ambient modes painted nothing): the world answers ONE
animation identity the `[zxq]` sheet's `opening` key names, picked on
the sheet's own row below the canvas presets — a click is the save
(the reload stays the owner's own verb). The DEFAULT is the master
class **o-flash**: `oxyzenQ-systems` at the canvas's exact center,
ONLY the `Q` in the brand purple #A855F7 and every other glyph white,
as large as the output allows (a 112 px cap; a narrow canvas scales
the word down so it always fits) — a fast flash in, a full-presence
hold, then a slow fade to nothing, and the bubbles paint on the very
next frame. The other door is **blackhole-birth**
(night-cybergym-8, the heritage): a point appears at the canvas's
center, grows, blinks three times, then collapses — the implosion-
fade with the expanding shock ring, an ending never a destruction
— and the bubbles emerge from the collapse's point, drifting each to
its home with an eased, slow settle. Both sequences are paint-only:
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

**The bubble animation** (night-cybergym-13, the owner's ask: "4
animasi untuk semua sinkron bubble dan button focus"): one motion law
every pressed bubble AND every pressed window cell ride,
synchronized on one clock, picked on the sheet's own row below the
canvas presets — a click applies REALTIME (no reload, no turn-off;
the save rides the sheet's dirty flag). Six doors
(night-cybergym-14, the owner's count): **halo-shimmer** (the
DEFAULT, the luxury one, night-cybergym-16: two aura rings breathe
around the pressed bubble in counter-phase — one swelling while the
other retracts, the quiet luxury of a halo that never rests; the
second ring was MADE REAL at night-cybergym-16 after shipping as a
ledger-only word — the owner's "nothing i see" was the gap between
the words and the wire), **aurora-lift** (the pressed ink rides up
on a slow cosine arc and settles, wearing a soft aura — the
owner's "naik turun kalo ditekan"), **ripple** (a thin ring expands
from the pressed bubble and fades, over and over while the key
holds), **pulse** (the rim and fill breathe on a heartbeat),
**comet** (a bright highlight orbits the rim), **liquid-sink** (the
pressed ink eases DOWN into its own pooled glow and rises back —
the mirrored arc of the aurora lift, deeper than the crest; the
pool beneath the box was MADE REAL at night-cybergym-16 the same
way). The home box never moves — the hit-test and the touch center
stay honest; only the paint does.

**The foreground terminal guard** (night-cybergym-14, the owner's
ask: the game keys "kotor banget" the terminal that runs the
player): while the player owns the foreground, its terminal rides a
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

Every text surface — the bubbles' letters, the set-master window,
the entry strips, the [Q] console — rides **oxyzenQ-systems znQ**
(night-cybergym-8): the local face cut for zenictra alone,
Monaspace-Krypton-inspired (every 45-degree bar terminal
chamfered, every ascender crown and stem foot cut, the round
estate keeping its curves), sized by a two-tier hierarchy — the
brand line and the section titles lead a notch above the body
labels, never one flat size. From there:

- **Play mode (zenictra-v3S, the independent-channel architecture)**
  — press a key with a bubble, and the bubble's OWN finger lands on
  the virtual touchscreen at that bubble's center. `mode = "tap"` is
  one touch per press; `mode = "hold"` plants the touch on keydown
  and lifts it on keyup — every bubble owns its multitouch slot, so N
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
  finger cursor comes home on the release itself. A click goes down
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
  arrows walk a diagonal, and the default movement square (W/A/S/D)
  ships with them — press-and-hold `w` and the FPS character walks
  up. The letter itself is never
  consumed (the tap is passive by law) — on KDE that half meets
  Plasma's desktop search when no window holds focus; see the
  FAQ's KRunner answer before aiming bubbles at close buttons.
- **The set-master — the bubble-setting mode (three right-clicks on
  a bubble's ring, or the window's `setup-float-position` row)** — on
  the desktop, not a key and
  no terminal verb: F1 collided with every app that owns it (a
  browser opens its help first), so the mode left the keyboard
  (night-masterclass-5) and the terminal verb that later carried it
  retired with its bell (night-masterzen-1) — the overlay's own
  lanes are the mode's only entries. The gesture rides
  the overlay's own pointer lane (three right-presses within
  1.5 s on any ring, counted by a pure cadence law; a pointer-locked
  game never delivers those events, so the gesture cannot fire
  mid-game). And since night-masterzen-2 there is the CONSOLE:
  the SET-MASTER — always on screen, never part
  of the config's bubble list, never colliding with it (reserved
  chrome) — whose face, since night-masterzen-3, is the owner's
  engrave `[Q]`: a single click opens the oxyzenQ-77ADC (Adaptive
  Dynamic Curiosity) window, ONE
  complete floating panel at the canvas's CENTER (the same
  rounded-box craft the menu windows always carried) — the whole
  set-master estate in one place. Since night-cybergym-4 the
panel is a phone-screen frame — 554 wide (the width FIXED
  whatever the estate grows to), the height riding the owner's
  HEIGHT-ONLY RESIZE (night-cybergym-5: drag the grey bar in the
  bottom edge, the bottom edge following the finger inside a
  300..=900 band — night-cybergym-7 recomputed the floor for the
  widened footer, night-cybergym-10 again for the three-row footer
  and its own footer gap — the width never moving) — with the PLAIN header
  (night-cybergym-9, the owner's revision: the two `Q` glyphs of
  night-cybergym-5 retired — "header yang ada two Q hilangkan kita
  ganti biarkan polos tapi masih bisa di move" — the grip strip
  stands a plain deep-grey band, #4C walked from the rim's #80,
  40% toward black, the solid law holding, the whole row still
  the drag handle) and the banner (the
  brand line wearing the KRYPTON title face, the oxyzenQ-systems
  crystal-cut glyphs, one scale above the body) pinned at the
  top, `close` / `turn-off-zenictra` pinned at the bottom —
  beside the VERSION row (night-cybergym-7, the owner's ask:
  `v` + the package's own version, cut from the manifest at
  compile time, never a hand-stale copy; night-cybergym-10
  retires the dash rule between the verbs and the version row —
  "ada stale '-' di bawah button turn-off-zenictra" — the
  footer is the two verbs and the version, nothing between, its
  row gone with it; night-cybergym-11 retires the engraved
  tone lane with it — "button closed dan turn-off-zenictra
  sekarang stylenya harus sama seperti theme, jadi remove bro
  style red dan yellow itu karena menurut gue ngak
  sinkron/inkonsistensi" — both exit verbs paint the THEME
  gradient like every other row, the tone lane deleted whole,
  only the edit form's refusal blink keeping its own red/yellow
  pair, a field's verdict color, never a button style;
  night-cybergym-12 gives `close` the same elegant 180 ms fade
  turn-off rides — the owner called the instant-fold/elegant-fade
  split inconsistent, and the window now eases out as one panel
  before the menu folds) — and the sections SCROLLING between them (the wheel, or a
  press-drag on the panel's body — the touch-scroll law, the
  content clamped to its own height, every content change
  re-measured; night-cybergym-7 adds the owner's scroll
  indicator: a thumb riding the right border's inside edge —
  night-cybergym-9 retires the dashed segments for ONE SMOOTH
  bar, the height-resize handle's own rounded craft stood
  upright ("dots indicator scroll di border right itu jangan
  pakai dots bro pakai yang stylenya sama seperti di border
  bottom yang untuk resize height bro") — its length the
  viewport's own share of the
  content at the scroll's own place, nothing painting while the
  content fits; an unmoved body
  press or a click outside is SWALLOWED — night-cybergym-5, the
  only-button law: the window resolves on its own verbs alone,
  never on a stray click):
  `MAIN` (night-cybergym-7, the owner's redesign: the titled
  sections carrying the rule between the groups — since
  night-cybergym-9 the SMOOTH RULE LINES: every separator is a
  4 px rounded bar spanning the content's width, the
  height-resize handle's own craft laid horizontal, the air
  around it the sub-box gap the scroll reads — "isinya itu ada
  gap/border subbox ... pakai line smooth kayak style di
  indicator bottom border tadi bro" — the banner's rule leading
  below the copyright, the viewport's FLOOR LINE closing the
  estate above the close button across the footer's own 10 px
  gap (night-cybergym-10, the owner's ask: "diatas button close
  kasih gap bro biar ngak collision sama border line" — the 4 px
  bar rides the band's top and clean air stands between it and
  the close row, the old 5 px seam left ONE pixel, the eye read
  a collision), "dan bawahnya juga diatas
  button close itu karena disana batas gap terakhirnya", the
  dash glyphs retired whole) —
  `save-setup` FIRST (night-cybergym-5, the owner's
  vertical order — the settle row at the estate's head: settle the
  edit mode, write the whole layout and the settings at once),
  `setup-float-position` on its own row beneath it (the ONE door
  that remains of the separation law: the positioning scope — drag
  only, the keyboard silent, a game key pressed mid-drag can never
  rebind a bubble; the desktop cadence — the three-right-press
  gesture — keeps the classic FULL mode, both powers), the
  key-list counter (`list-bubble-keys: 6/50`), the KEY LIST
  (`key-1: a` ... `key-6: =` — one indicator row per live
  bubble, the arrows by their words; indicators, never buttons),
  and the EDIT FORM (night-cybergym-7, the owner's redesign —
  the 3-second settle lane retired whole): the section title
  `edit-bubble-bellow`, the number field `bubble-to-edit-no`
  (click it to focus, the typed digits landing live), the
  readonly indicator `current-key-use` (following the typed
  number realtime — bubble 4's own key the moment `4` is typed),
  the key field `change-key-to` (letters build a word — `left`
  binds the left-arrow button, never mistaken for the free key
  `l` mid-word; a digit, a symbol, or an arrow key IS the word,
  replacing whatever stood), and the `confirm` button — the
  judge runs on the CLICK, realtime, no delay to wait out: a
  free domain key rebinds the numbered bubble LIVE (the icon and
  the function following), the target's own key is the clean
  no-op, and a wrong answer refuses in the owner's two colors —
  an invalid input blinks the field solid RED, a taken key
  (the collision) blinks it YELLOW, the blip standing until a
  correct confirm resolves it — the terminal's verbose line
  printing the same words beside), the bubble-count steppers
  (`add-bubble+` /
  `del-bubble-`, the label naming the live count over the 50-key
  law), and the session rows (the named pills, the active one
  wearing `[active]`, a click loads; `add-session` types a name,
  `del-session` frees the active one);
  `ADVANCED` — the color row (the saved swatches, the active one
  carrying the mark, `type` opens the on-screen hex strip, a wrong
  format like `#ffff` refuses with the indicator on the input
  field, "wrong format colors", never a crash; `remove-colors` frees
  the slot the active color holds, the owner's ten-slot law), the
  style row (the SEVEN shapes in the owner's own words — hexagon,
  octagon, circle, orion the four-point star, rounded-square,
  cut-corner-squareCyber45deg, box — the active one wearing
  `[active]`), the `size+` / `size-` steppers (12..=64, the hit
  region following), the `fade+` / `fade-` steppers (0.0..=1.0, the
  label carrying the live decimal), the oxyzenQ-77ADC row
  (adaptive / low-latency / balance — the oxyzenQ-77ADC touch lane's
  busy-spin budget; since night-cybergym-2 the click retunes the
  live spin tail on the spot, the very next click riding the new
  profile — `[active]` naming the one in
  use, the whole mechanism measured and FAQ'd in
  [docs/ENGINE.md](docs/ENGINE.md)), and the theme row (night-masterzen-4, the owner's ask:
  "total ultimate focus for theme style floating window control
  center") — eleven whole-look presets, one click each, the gradient
  PAIR every bubble and the console paint applying REALTIME and
  persisting in `zenictra.toml`: `spaceship` (the owner's own idea —
  deck steel #8fa9c9 fading into hull black #141a22, the
  cold-instrument cockpit; the steel brightened at night-cybergym-6
  so it can never read as mariana's trench), `z-cyber-blade` (the
  estate's cyber heritage — a cyan blade #00c8ff over near-black
  #0d1520), `neon-purple` (the shipped brand pair itself, #a855f7
  into #281838 — the DEFAULT, so a fresh install keeps its look
  byte-for-byte; the end is night-cybergym-6's KRYPTON DEEP slate,
  the brand hue held at true dark), `laser-nanoseconds` (the
  latency lane's own color — a coherent green beam #2eff7b over
  the dark housing #04120a), `mariana` (the agent's first design —
  deep-ocean steel #0e3a5f into trench black #030a10, the ledger's
  own depth rule), and `terminal-amber` (the agent's second
  design — the CRT phosphor #ffb454 over dark housing #231708, the
  consoles this one comes from), and the zyntralium ports
  (night-cybergym-7, the owner's ask to bring the sibling project's
  theme family home: `forest` (the deep woodland — leaf-green
  #7cb342 over the forest-floor dark #1f2c11), `carbon` (the
  near-mono industrial — silver #d6d6d6 over near-black #0a0a0a),
  `atomic` (the retro lab bench — atomic orange #ff6d00 over the
  rust-dark #321c0b), `cafe` (the warm coffee-house — caramel
  #c68b59 over the coffee-dark #2b2017), and `depth-sea` (the deep
  ocean — bioluminescent teal #1fbfad over the abyss-dark #112c29);
  the other seven zyntralium palettes measured as twins of the
  seats above and stayed home — the numbers live in the
  night-cybergym-7 audit record). Every pair rides the dark-end
  law (night-cybergym-6: no end lighter than 25% lightness, the
  letter ink always in contrast). The theme's end also rides the BOOT law: the picked
  theme's pair wins over the config's legacy `[global]` end, the
  color lane's start refinement layered on top. The window's own
  panel stays PURE BLACK whatever the theme (the owner's law: the
  control center is netral, no color conflicts behind the rows — a
  compositor blur is not a thing a shm renderer can buy honestly,
  so the solid is the law);
  `PROGRAM` — the canvas rows (`canvas-screen:` names the
  LIVE output — the machine's own truth, read from the compositor,
  never a stored guess; the preset pills with `[active]` on the
  active one. night-cybergym-4's adaptive law: the `add-custom` /
  `del-custom` cells are retired — zenictra is dynamic and aware of
  the OS's own condition, the coordinate limit is the kernel's, not
  zenictra's, and the preset table is curated by hand in the file
  while zenictra is off — a rare change needs no button), the
  opening-cinematic row below the presets (night-cybergym-13, the
  owner's placement: "untuk opening-cinematic ini taruh dibawah
  button canvas-screen-autodetect") — the two doors (o-flash the
  default, blackhole-birth the heritage), the saved one wearing
  `[active]`, a click the save — and, between them, the
  bubble-animation row (night-cybergym-13, six doors since
  night-cybergym-14: halo-shimmer | aurora-lift | ripple | pulse |
  comet | liquid-sink, halo-shimmer the default and the luxury one
  since night-cybergym-16, a click applied REALTIME — the next
  pressed bubble and cell ride it, no reload),
  `close` (the panel folds, the setup untouched), and
  `turn-off-zenictra` (the overlay leaves the desktop through the
  same clean teardown the compositor-gone path walks; the tap's
  on/off stays the CLI verb's lane). The set-master console itself
  WEARS the active shape — hexagon theme, hexagon set button —
  never a stale circle. The
  window is modal (any off-cell click closes it), the cell that
  does not apply renders dimmed, and every click answers on the
  next frame — the tuning law the sheet carried, one panel wide
  now. The entry strips (the typed hex, the session name) replace
  the window while one stands and return to it on commit. Since
  night-masterzen-3 the
  console is MOVABLE (the owner's ask): in the edit mode press it
  and walk with the button held — it parks wherever the release
  lands under the same grab law a bubble carries (a click that
  never leaves a few pixels still opens the window), the place
  persists in the config (`console_x` / `console_y` under
  `[global]`, written by the drag-save). Every change lands in
  `zen.toml` (see below) on the player's
  own loop.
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
  a Wayland session and `/dev/uinput` write access (the udev
  uaccess rule — `sudo cp scripts/package/60-zenictra-uinput.rules
  /etc/udev/rules.d/ && sudo udevadm control --reload-rules &&
  sudo udevadm trigger`, then log out and back in; no group
  membership, no sudo after that — the installer plants it);
  both refusals name the fix.

Kernel state is inspectable with stock bpftool: the pin directory
`/sys/fs/bpf/zenictra/` carries `tap` (program), `tap_link` (link),
`control` (gate + player pid), `events` (ring buffer), and `dropped`
(the overflow ledger, night-masterzen-4 — the drop count the player
polls to resync held state; `zenictra status` prints the pin count
from the same inventory, five pins under a complete attach).

## The config

`~/.config/zenictra/zenictra.toml` (XDG respected). The bands: at
most 50 bubbles (the owner's law), one bubble per key `a`..`z`, opacity 0.1..=1.0,
size_px 12..=64, coordinates are output pixels. The example file
([assets/zenictra.toml.example](assets/zenictra.toml.example))
carries the shape: the W/A/S/D hold square for a game's movement
keys and a Q tap bubble over a browser button. In-game, lower the
opacity — the overlay must not eat your eyesight. The parser is
hand-written (the serde law): the zenictra SUBSET of TOML, and
anything outside the subset refuses with the line number and the
reason.

### The oxyzenQ-77ADC settings file — `zenictra.toml`

The set-master console's realtime settings ride the ONE file,
`~/.config/zenictra/zenictra.toml` (night-cybergym-3, the one-file
law: the bubbles, the chrome, and the settings sealed together,
one SHA-256 over every byte above the seal line): bubble style
(the SEVEN shapes, hexagon the default), size 12..=64 px, opacity
0.3..=1.0 (the 30% floor, night-cybergym-4 — below it the overlay
is hard to see), the whole-look theme (eleven presets,
`neon-purple` the default — the shipped pair; its
end wins the boot law over the config's legacy `[global]`
gradient), the active color and at
most ten saved color slots, the oxyzenQ-77ADC engine profile
(adaptive / low-latency / balance), the opening cinematic
(night-cybergym-13: o-flash | blackhole-birth — the brand flash
the default), the bubble animation (aurora-lift | ripple | pulse | comet |
halo-shimmer | liquid-sink — aurora-lift the default, applied
realtime on the click), at
most ten named edit
sessions (a session's layout: at most 50 bubbles, the owner's
50-key law — and its look lanes since night-cybergym-11: the
theme, style, engine, opening, and bubble animation riding beside the
layout), and
the canvas presets (at most ten; the default
1920x1200 plus the customs the owner adopts — the active one is
the coordinate space the default layout generates for, so a fresh
bigger machine spreads the pad). The window's session rows wire
them live: the live layout saves under a typed name (`add-session`
opens the name strip, a same name re-saves), a click on a pill
loads its bubbles (the config follows on the player's loop, the
saved name becoming the active one), and `del-session` frees the
active one — the named presets for
"my pubg setup 1" and "my cod setup" the owner asked for, one
click apart. night-cybergym-11 carries the look lanes with them,
end to end (the owner's ask: "fungsi save/loads session itu punya
ability advanced bisa save config theme, style, scheduler engine,
opening theme, end to end"): a saved session cuts the live theme,
style, engine, opening, and bubble animation beside its layout,
and a load applies
them REALTIME — the same laws their own rows ride; a legacy
session (saved before the lanes) loads with its Nones, keeping
the live values, nothing forced. The typed-hex color strip is the same craft: the
format contract is the file's own (`#rrggbb`, the `#` required),
a wrong format refuses with the field's indicator, and a full
palette needs one slot removed before a new color saves. Every
click in the oxyzenQ-77ADC window answers on the next frame, and every
change lands in the file on the player's own loop — realtime, no
restart.

The OPSEC posture, two fences deep: the file carries a SHA-512
hash of its own bytes, and every load recomputes and compares — a
mismatch (tampering, corruption, a collision attempt, injected
content) REFUSES TO RUN, named, with the fix: repair the file by
hand while zenictra is off, or `zenictra config-setup-new` plants
a fresh one. While the player is alive the file (and the bubble
config) ride mode 0444 — read-only; hand edits want zenictra off.
The honest statement: the permissions are the fence, the hash is
the detector — defense in depth, not a cryptographic seal against
a sophisticated root attacker. The same root law the bubble
config carries applies: a redirect into `/tmp` or its kin is
refused, named. The parser is the same hand-written TOML subset
(the serde law holds for both files).

## Limitations (honest)

The boundary, stated once, without apology:

- **Letters only.** The tap observes A-Z press/release — by
  kernel-enforced filter, F1 included in nothing. Numbers,
  modifiers, and F-keys are not macro material.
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
TOUCHSCREEN's evdev node back (zenictra-v3S): a tap keydown lands
ABS_MT_SLOT + a fresh tracking id + the position at the bubble's
center + BTN_TOUCH 1 -> 0 with no motion axis anywhere on the wire,
a hold keydown plants the touch until the keyup, and the
MULTITOUCH law holds byte for byte ('a' down + 'w' down are two
SIMULTANEOUS touches on their own slots with exactly one BTN_TOUCH
1; 'a' up lifts its own slot alone, the button staying 1 until the
last touch lifts — the phone shape, the retired one-button law's
replacement); the AIM-JUMP RETIREMENT is pinned on the wire itself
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
For zenictra-v3S the owner's run has happened too (2026-12-20, the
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

CI (Dragon Guard) runs, on every push: the stable gate via
`build.sh check-all -q` and the eBPF lane standalone (ci.yml); the
supply-chain pair — cargo-audit over every lock and the cargo-deny
graph gate (audit.yml); the wholesale non-code gates plus the lint
quad (gate-keepers.yml); the proof battery (proof.yml); the Kani
bounded-model-checking lane over the pure laws (kani.yml) — since
night-frontier-Z1 that includes the ring's capacity arithmetic and
the touch wire itself: the MT protocol B frame laws, the
tracking-id wheel, the BTN_TOUCH edge, and the books over every
legal interleaving, all machine-checked whole-space; the
resource contract session — cold start, idle/sustained/burst CPU,
RSS, self-exit, tap memory (resource-contract.yml); the
supermassive whole-chaos lane — the lifecycle journey, the tap
metrics over all 26 letters with the per-event kernel budget
(counted instructions beside the kernel's own run-time clock) and
the verifier-contract row (the admission cost pinned per kernel leg
from the pinned program's own fd — bpf(BPF_OBJ_GET) on the pin,
the LTS-drift signal, published every push), the syscall economy of
one touch lifecycle (K = 3
syscalls exact: two whole-frame writes and the one hold sleep,
nothing else on the device, under the stock strace), the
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
pure core (miri.yml) — micro-split into parallel family jobs and
held to the CI compactness law (night-masterzen-2: no lane runs
long past its budget until something cancels it; the interpreted
lane never compiles the doc-tests, and its heavy paint pins run on
miri-sized fixture canvases so the whole lane settles in the
~5-minute band with the rest); and the fuzz regression net over the pure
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
own guarantees: the tap observes letters only and stores nothing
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

A downloaded binary proves itself before you run it — the commands,
the pinned fingerprints, and the per-depth contract live in
[docs/VERIFY_RELEASE.md](docs/VERIFY_RELEASE.md). `zenictra -V`
prints the build facts and the masked signature on any machine
(offline); `zenictra sig` recomputes the blake3 anchor and binds the
running image to the commit's signature — the 6/6 AUTHENTIC lane is
the maintainer-signed build, and a registry build answers TAMPERED
honestly by design (D5 has no `.git` to verify against). The
reproducible rebuild recipe ([scripts/release/repro-build.sh](scripts/release/repro-build.sh))
lets an independent host rebuild the published bytes from source.

## Roadmap

- M0 — DONE: the attach/on/off/detach lifecycle, the `EV_KEY` gate,
  the pinned control map and ring buffer, the layer-shell rendering.
- M1 — DONE: the uinput injection lane — one virtual pointer with
  absolute axes and BTN_LEFT; the tap carries press AND release so
  hold mode has both halves. Superseded for play mode by the v3S
  multitouch lane (night-cyberblade-2): the pointer stays the
  replay/arrow/edit device while the touchscreen takes the bubbles.
- M2 — DONE: the configurable bubbles (the serde-free TOML config,
  up to 100 at landing — 50 since the owner's key law
  (night-masterzen-2, MAX_BUBBLES), the hold behavior (the tap
  mode retired in night-cybergym-3), the purple
  gradient at the configured
  opacity, the arrow injects since night-masterzen-1 — the default
  movement square holds the four arrows) and the edit mode —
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
SIGKILLs, every landing old-or-new), not merely documented. One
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
plus a 200 µs busy-spin tail, and the click battery pins the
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
   handover.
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
  observability (letters only, press and release — never text, by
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

© 2026 rezky_nightky (oxyzenQ). All rights reserved. zenictra and the
zenictra logo are trademarks of rezky_nightky (oxyzenQ).

<p align="center">
  <em>No daemon. No X11. No reaching for the mouse. Just keys.</em>
</p>

<p align="center">
  <em>built with curiosity</em>
</p>
