<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# Credibility Ledger

The one file a skeptic should read first. It answers three questions
with instruments, not adjectives: what this project claims, what
proves each claim, and what is deliberately out of scope. Every entry
below carries the exact command that re-runs the instrument — a claim
whose command fails is a real bug, and reporting it is welcome; a
claim whose command passes is settled, and re-litigating it without a
new instrument is noise.

## To the reviewer who arrived through a fragment

If you skimmed a few files and something looks wrong or "fake", do
not report it yet. This tree is deep: most apparent gotchas are
already named in the ledger below, in the module docs that implement
them, and in the dated audit records under [docs/](README.md). The
audit history is deliberate — the tree grows by named, dated tasks
with honest deferrals, and the deferrals close by landing, not by
being edited out of the record.

## The claims, and their instruments

| # | Claim | Instrument (re-run it) |
| --- | --- | --- |
| 1 | The tap lifecycle is real: attach plants the pins, on opens the gate, off closes it, detach leaves nothing | `sudo python3 scripts/proof/nightproof.py --binary target/release/zenictra --user "$(id -un)"` (the PROOF-VERDICT line; the CI proof lane runs it on every push) |
| 2 | The scene renders the configured bubbles, pixel-verified: at startup, under a press, under the edit-mode flip | the same battery — "the scene renders the configured bubbles at startup — N px changed", "the press feedback brightens the bubble...", "the edit command flips the edit mode — N px repainted... restored" |
| 3 | The tap is fast: median 0.0 ms, max under the 200 ms bound | the same battery's latency rows; the supermassive tap metrics over all 26 letters with percentiles (`sudo scripts/supermassive/supermassive-test.sh --full --binary target/release/zenictra`) |
| 4 | The ring buffer drops nothing under load | the proof battery's 60-key burst, the supermassive 500-key storm (both zero-drop rows) |
| 5 | The kernel floor is 6.6 LTS, and below-floor kernels refuse with the floor named | `cargo test` (the pinned verdict tests), plus the KVM matrix: 5.4/5.15/6.1 legs refuse, 6.6/6.8/head and 6.12-rt legs run the full battery (.github/workflows/supermassive-e2e.yml; the RT line keyed as its OWN line — night-frontier-Z10 row B) |
| 6 | The observation domain is exactly the 50 keys (a..z, 0..9, the ten no-shift symbols, the four arrows), press+release, nothing more | `cargo kani` (the filter-laws family proves it over all 2^32 keycodes), the unit tests, the fuzz targets, and `python3 scripts/proof/audit_keys.py` — the written table against the kernel predicate, the kernel header and the glyph face, static on every push (gate-keepers section 2) |
| 7 | A key press becomes a real touch at the bubble's coordinates: tap, hold, and the multitouch law, byte for byte (zenictra-oxyzenQ-77ADC) | the click battery — pr_click.py reads zenictra-virtual-touchscreen's evdev node (ABS_MT_SLOT + tracking id + position + BTN_TOUCH 1 -> 0; quiet while held; two bubbles hold together, each lift its own) and pins the aim-jump retirement (the pointer's node stays at zero events during bubble presses) |
| 8 | The player costs almost nothing | the resource contract session (.github/workflows/resource-contract.yml — idle CPU, sustained/burst CPU, RSS, self-exit; the RRC-VERDICT line and the JSON report artifact) |
| 9 | The binary links no X11/xcb and embeds the tap object | the supermassive static battery (soname probe, byte probes — run with the self-test lane) |
| 10 | No serde anywhere first-party | `./scripts/gate-keepers.sh` (section 8, the lockfile reachability walk) and `cargo deny check bans` |
| 11 | The release bytes rebuild byte-identically on an independent host | `.github/workflows/reproducible.yml` (two hosts, one cmp) and `scripts/release/repro-build.sh --cold-two-pass` locally |
| 12 | The proof works on a second architecture | .github/workflows/cross-arch-parity.yml (the whole battery on the arm64 runner) |
| 13 | Every action pin is a real release commit SHA | `./scripts/gate-keepers.sh` section 9 (the freshness sweep; CI forwards the token for the strict verdict) |
| 14 | The master identity is owner-contributed, frozen for the project's lifetime, and integrity-pinned under three hash lanes | `./scripts/gate-keepers.sh` section 10 (the BLAKE3, SHA-512, and SHAKE256 lanes over IP-EVIDENCE/ plus the frozen master's byte-identity with the active asset); the live-estate sidecars verify with `b3sum -c assets/signature.b3sum` |
| 15 | A registry install reports its exact source commit on `-V` | `python3 scripts/gates/check-package-vcs.py` after `bash scripts/gates/check-package-size.sh` (the publish lane runs both per tag); the full registry-lane simulation — package, extract, build, `-V` — is recorded in [audit-night-cyberblade-1.md](audit-night-cyberblade-1.md) |
| 16 | The zero-drop outcome is the construction's own: the ring holds 2730 records in flight (65536 B / 24 B stride), and the 500-key storm's whole demand — 1000 records, even as one instantaneous burst — rides under it | The storm battery's construction row (`sudo scripts/supermassive/supermassive-test.sh --full --binary target/release/zenictra`; the row re-derives the capacity from src/ebpf/ring.rs's own literals) plus the Kani ring-capacity family (the floor law over its two orthogonal whole-space windows, the shipped cell, the record ABI) |
| 17 | The touch wire is machine-checked: the MT protocol B frames, the tracking-id wheel band, the BTN_TOUCH edge, and the active-touch books over every legal interleaving | `cargo kani` (the touch-frame and touch-books families, .github/workflows/kani.yml; src/ebpf/kani_proofs.rs) — the wheel over its whole reachable state space, the BTN edge over the whole count space, the frames as concrete cells (a heap-Vec walk under any symbolic input outmeasures the cap — measured), the books law as an induction step over arbitrary state and arbitrary legal action |
| 18 | The tap's per-event kernel cost is a counted straight-line body, measured on the kernel's own clock | The tap battery's budget rows in the supermassive full lane (sm_tap.py: the xlated instruction count via the stock bpftool, the measured average via `bpf_stats_enabled` — armed for the typing window and restored after; the margin labeled conservative, an engineering assumption stated as one) |
| 19 | The syscall economy of one touch is exact: K = 3 syscalls per complete touch lifecycle (two whole-frame writes, 144 B down and 96 B lift, plus the one hold sleep), nothing else on the device fd | The syscall economy battery in the supermassive full lane (`sudo scripts/supermassive/supermassive-test.sh --full --binary target/release/zenictra`; sm_economy.py spawns its own player under the stock strace — the KVM legs and the runner both carry it; a per-event write lane or a split frame FAILS the rows) |
| 20 | The verifier's admission cost is pinned per kernel leg on every push: the verifier's own processed-instruction count, cross-checked against the bpftool row's program, inside a labeled engineering band | The tap battery's verifier rows in the supermassive full lane (sm_tap.py: bpf(BPF_OBJ_GET) on the estate's own pin — the kernel's own syscall ABI, since no stock tool prints the field yet — plus the pin fd's fdinfo verified_insns, the fd closed after; riding the runner kernel and every full-battery KVM leg — the LTS-drift signal published per push) |
| 21 | The tap is hotplug-safe, empirically: input devices churn around it (ten plug/unplug rounds of a second keyboard, and one keyboard destroyed mid-press) and the delivery stays whole — every letter counted, the destroyed keyboard's press exactly once, the dropped ledger at zero | The survival battery's churn rows in the supermassive full lane (`sudo scripts/supermassive/supermassive-test.sh --full --binary target/release/zenictra`; sm_survival.py hotplug_battery — every seat: the runner and every full-battery KVM leg) |
| 22 | The tap is suspend-safe on the kernel's own S3 path: a REAL ACPI freeze/thaw (RTC alarm wake) with a held touch carried across it — the pins hold the SAME objects after the thaw (ids from the pins' own fdinfo), the post-thaw letter arrives, the held touch lifts on the wire (BTN_TOUCH 0), the dropped ledger at zero | The survival battery's S3 row in the supermassive full lane on the KVM legs (sm_survival.py suspend_battery; the guest's own init arms ZENMASS_SUSPEND only after the kernel's power surface proves out — the mem state and the RTC wake alarm — and the runner lane carries the named NOTE instead, a CI hypervisor nobody owns is nobody's to freeze; the S3 classifier's outcomes and the dropped row's arithmetic are dry-run locally, scripts/dev/dryrun-survival.py) |
| 23 | The atomic-save law is crash-physics, not reasoning: the drag-save lane SIGKILLed at randomized offsets inside the save window, and the config lands the old bytes or the new bytes every cycle — never a splice, never a truncation, never missing | The crash battery in the supermassive full lane (`sudo scripts/supermassive/supermassive-test.sh --full --binary target/release/zenictra`; sm_crash.py — the product's own edit verb and virtual-pointer drag driving Config::save, the OS-RNG kill offsets, the byte-equality judge whose every failure shape is dry-run locally, and the stranded-temp census published per run) |
| 24 | Each lifecycle verb's syscall spend is a pinned closed set (attach/on/off/detach, under an unfiltered strace): the pinned core from the product's own contract, the environment-open categories as observed notes, and any name outside both red the push it lands — the LTS drift signal at the whole-binary level | The allowlist battery in the supermassive full lane (sm_allowlist.py — the unfiltered stock strace per verb, the parser and classifier dry-run locally against pid-prefixed lines, resumed continuations, signal markers, and ENOSYS entries; the 'on' row pins the lift-off window, the parked loop's cadence honestly not the contract) |
| 25 | The verifier's admission cost is pinned per kernel line with a tight band (drift between pushes red the push it moves; an unpinned line red as its own forcing row), and the upstream history behind the signal is quoted for real — verifier.c absorbed 119 and 476 commits across the two measured cycles, evdev.c absorbed zero and eight, and the fentry target's own input.c absorbed two and twenty-six (none of the twenty-six touching the target's signature, verified in the v6.8 and v7.0 trees): the drift's home the verifier, the attach's own file watched | The drift battery in the supermassive full lane (sm_drift.py — the uname-keyed table, each pin with its provenance) and the living ledger rebuilt by the dev tool (build_drift_ledger.py — three watched files since Z9 row B, the GitHub commits-with-path listing; the compare API's documented 404 on the whole-cycle range recorded, quotes only what the API returned; the row-B rebuild also corrected a transcription typo in the evdev row — the alloc_flex sha is 323bbfcf1ef8) |
| 26 | The latency physics of one press is pinned per kernel line: the propagation chain measured in the input core's own clock at both ends (the injected keydown's stamp to the touchscreen down frame's stamp — the press, and the hold bubble's keyup-to-lift — the release), decomposed under the straced twin into the wake, the decision, the write cost, and the deliver slices (each an independently measured difference, drift red the push it moves), with the domain witness (the input core's stamps proven monotonic by bracket inclusion) and the closure row (two independently sampled bridge offsets inside a labeled 250 us band); the naive algebraic sum identity refused as tautological — the catching power lives in the segment bands | The latency battery in the supermassive full lane (`sudo scripts/supermassive/supermassive-test.sh --full --binary target/release/zenictra`; sm_latency.py — the untraced window carries the pinned propagation rows, the tracer's own cost the published A/B observation; the pin table calibration-open until the first green run's readings are baked) + the local dry-run's controls (scripts/dev/dryrun-latency.py) + the living ledger (LATENCY_PHYSICS_LEDGER.md) |
| 27 | The sustained half of the zero-drop law carries its number: the consumer's own drain floor is measured live per kernel line (the whole-window rate of the storm's own letter stream, saturated by the storm's pacing — a floor, not a ceiling, honestly bounded by the injector's pacing on a seat that keeps pace), pinned with a band — a drift below the band red the push it moves — and the paced ladder (three sustained rounds at 40/80/160 keys/s) holds the delivery whole with the dropped ledger flat through all of it | The storm battery's knee rows in the supermassive full lane (`sudo scripts/supermassive/supermassive-test.sh --full --binary target/release/zenictra`; sm_storm.py — the drain floor judged against the uname-keyed knee table, calibration-open until the first green run's readings are baked; the post-injection tail published where a backlog phase exists) + the local dry-run's controls (scripts/dev/dryrun-storm.py) + the living ledger (DRAIN_KNEE_LEDGER.md) |
| 28 | `zenictra setup` is a read-only LEDGER, never an installer: the canonical udev rule and the three systemd units ride the binary (include_str! single-sourced, the four files in the package include list), printed with their blake3 fingerprints and the copy-paste commands; the binary never writes /etc, never runs sudo, never enables a unit, never touches the uinput ACL — five never-does lines pinned by tests; `--check` answers honestly (OK / MISSING / STALE / DENIED / INCONCLUSIVE, exit 0 only when every row is OK, a drifted file named STALE never assumed fine), `--emit` prints the canonical bytes for the packager's redirection, `--json` carries the machine surface, and the uinput probe tries the OPEN itself (the exact capability `on` needs, its refusal named) | The verb in the CLI (`zenictra setup` / `--check` / `--emit <section>` / `--json`; src/commands/setup.rs) + the pure-law suite (test/setup_tests.rs: the content judgement, the fingerprint shape, the JSON escaping, the refusal vocabulary, the never-does contract) + the session record (docs/audit-night-frontier-Z8.md) |
| 29 | The witness tax of the tap's presence is pinned per kernel line: the cost the host's own input path pays for the tap being attached (the fentry dispatch and the in-kernel filter the host's write(2) on /dev/uinput now carries), measured as the pair-spanning w_r interval — one press is two writes (the KEY event, then the SYN), both dispatched through input_event(), the very call the tap hooks — attached against detached through the product's own verbs in one ABBA window, no player in either state (`on` cannot run detached, the lifecycle's own law, stated); the level contrast kills a linear envelope exactly (both means sit at the window's temporal center), the far pairing is the pure drift meter (level minus far = 2R), and the gates refuse a past-ceiling reading, a drifting window, and an unstable phase, while a NEGATIVE reading is published as the noise-floor finding, never a red (the tap cannot make the host's path faster; a negative is the noise's shape, never physics — the first live round's own lesson); the stated limit — an envelope curved like the state pattern itself is indistinguishable from a tax by any four-phase contrast — is named, never hidden | The witness battery in the supermassive full lane (`sudo scripts/supermassive/supermassive-test.sh --full --binary target/release/zenictra`; sm_witness.py — the ABBA walk over the standing plane, ending attached per the leave-standing law; the pins baked from the first green e2e runs, each with its provenance: 6.6 at 2, 6.8 at 4, 7.0 at 0, each +-6) + the local dry-run's controls (scripts/dev/dryrun-witness.py — the planted-tax model caught RED by the real judge against the baked pins while the flat and negative models pass green, the ABBA algebra exact to the microsecond) + the living ledger (WITNESS_TAX_LEDGER.md) |
| 30 | The seat's clocksource is named and floored before any nanosecond pin rides it: the current clocksource pinned per kernel line as an allowed set (a ruler outside the set red the push it lands — every nanosecond pin this estate publishes rode it), and the ruler's empirical floor measured as the minimal nonzero successive CLOCK_MONOTONIC delta over a bounded sample loop, red above a labeled 100 us ceiling (the refined-jiffies disaster, where every nanosecond claim is a lie) (night-frontier-Z10 row C) | The clocksource battery in the supermassive full lane, called before any measurement it guards (`sudo scripts/supermassive/supermassive-test.sh --full --binary target/release/zenictra`; sm_clocksource.py — the table calibration-open until the first green run's readings are baked) + the local dry-run's controls (scripts/dev/dryrun-clocksource.py — the changed ruler and the refined-jiffies floor caught RED by the real judges; the sampler run live, pure userspace) + the living ledger (CLOCKSOURCE_LEDGER.md) |
| 31 | The tap's straight-line body is machine-checked as a shape, not a count: every explicit control edge of the xlated image lands in-bounds and points forward (no back-edge — the verifier admits bounded loops since v5.3, so no-loops is a property of THIS body), the numbering is dense, an exit exists, and no region is orphaned (reachability over eBPF's own fall-through semantics) — red the push a structure change lands (night-frontier-Z10 row D) | The tap battery's CFG rows in the supermassive full lane (`sudo scripts/supermassive/supermassive-test.sh --full --binary target/release/zenictra`; sm_tap.py `_cfg_rows`, riding the budget row's own dump) + the local dry-run's controls (scripts/dev/dryrun-cfg.py — the back-edge, the out-of-bounds jump, the dead region, the no-exit body, the desync, and the numbering gap all caught RED by the real judge) |
| 32 | The eBPF-only bet's comparative half is measured, not argued: the pinned ydotoold witness (ydotool v1.0.4 — the daemon shape the distros ship; source sha256-pinned, binary digest published per run) censused at idle beside the estate in the same 10 s window — the daemon holds a process, a live socket (counted in the kernel's own /proc/net/unix table), a pinned-category fd surface, and pinned RSS/fd counts per kernel line; the estate between sessions holds zero processes and zero sockets, measured from the process table and the kernel's own unix table every push (night-frontier-Z10 row A) | The daemon comparison battery in the supermassive full lane on the full-battery KVM legs (sm_daemoncompare.py, riding the staged witness; the runner lane carries the named note) + the staging lane's supply-chain law (supermassive-e2e.yml's payload job: the sha256-verified v1.0.4 tarball, the pinned container build, the rootfs staging) + the local dry-run's controls (scripts/dev/dryrun-daemoncompare.py — the backdoor fd, the drifts, and the forcing row caught RED; the /proc parsers pinned, one author's catch recorded) + the living ledger (DAEMON_SHAPE_LEDGER.md) |
| 33 | The KVM matrix carries a PREEMPT_RT line: the full battery runs on the pinned Debian trixie RT kernel (6.12, pool-pinned by sha256, the config checks done at pin time from the deb's own /boot/config — PREEMPT_RT/BPF_SYSCALL/BPF_JIT/DEBUG_INFO_BTF/FUNCTION_TRACER/DYNAMIC_FTRACE all live), and an RT kernel is keyed as its OWN kernel line by the single-sourced, RT-aware keying every uname-keyed pin table rides — no plain line's pins ever judge an RT seat; the leg's pins are baked from its own measured readings, never from a plain line's (night-frontier-Z10 row B) | The rt-6.12 leg in the supermassive-e2e matrix (the pinned deb, the staging lane's xz decompress, the full battery on the guest) + the single-sourced keying (sm_drift.py `_major_minor`, imported by every keyed battery; the line-parse controls in scripts/dev/dryrun-clocksource.py) |

## Deliberately out of scope (named, not hidden)

- **Click-through on a pointer seat** — the headless CI seat has no
  pointer; the empty-input-region construction is proven by code and
  protocol shape, and the desktop acceptance is the owner's run —
  now recorded (2026-12-19, Waydroid + Free Fire on the published
  v1.0.0, [audit-night-cyberblade-1.md](audit-night-cyberblade-1.md))
  while the CI scope stays as stated.
- **The KDE KWin seat** — sway is the CI seat; KWin is the owner's
  seat. The layer-shell protocol is the shared contract; the CI
  cannot claim KWin's behavior.
- **The compositor's (or the Android container's) consumption of the
  injected touch** — the
  click battery proves zenictra's virtual devices EMIT the right
  events (the touchscreen's MT bytes, the pointer's silence during
  bubble presses); the container turning them into game touches is
  container-standard behavior, and the acceptance run is the
  owner's — recorded 2026-12-19 (Waydroid + Free Fire: the
  run-sprint, fire, and jump rows,
  [audit-night-cyberblade-1.md](audit-night-cyberblade-1.md)). A
  dated owner's record, not a re-runnable instrument, and stated as
  exactly that. For the touchscreen's multitouch consumption the
  beta run added the second dated record (2026-12-20): every point
  registers on the wire (a host browser multitouch test, outside
  the battery), and the consumer's ceiling is measured at ~2
  simultaneous touches on Waydroid — the input path's cap, not the
  wire's, and the game's own ceiling untested behind it
  ([audit-night-cyberblade-2.md](audit-night-cyberblade-2.md)).
- **The README's rendered look on a given host** — the logo's
  260px seat renders through whatever image pipeline the reader's
  platform carries (GitHub's included); the committed bytes are the
  contract, and the three lanes in `gate-keepers` section 10 verify
  those, not any host's rendering of them.
- **Chord binds and keys outside the 50-key domain** — `ctrl+1`,
  `ctrl+shift+c`, the F-keys, space and every shifted spelling are
  refused by design (the owner's simplicity law): the ring record
  carries a key code and a value, never a modifier state.
  `python3 scripts/proof/audit_keys.py --config ~/.config/zenictra/zenictra.toml`
  names every out-of-domain and double bind in a config.
- **A smooth run inside a target** — Waydroid, Steam through its
  runtime and every other container are set up from their OWN
  settings; zenictra owns the wire alone (the touch bytes the click
  battery reads back). By the owner's own word (night-cybercryo-1)
  no 99%-smooth promise is made, and no instrument claims it.
- **The target's own shortcuts** — the tap is passive, so a bubble
  key the focused app also uses fires both (the owner's YouTube
  `f` to `v` rebind, reported at night-cybercryo-1). A dated
  owner's record, not a re-runnable instrument, and stated as
  exactly that.
- **crates.io / releases** — the lanes exist and are dormant until
  the owner cuts the first tag (the no-bump law).

## The rule the ledger runs under

A claim that outruns its instrument is theft of trust (the CoC's
honesty clause). When the tree and this ledger disagree, the tree
wins and the ledger gets a dated correction in the same commit.
