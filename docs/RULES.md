<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# zenictra rules — the law inventory

The laws this estate runs under, each with its enforcement seat.
The README carries the contract narrative; this file is the
inventory — one law, one line, one gate.

## The product laws

| Law | Enforcement |
| --- | --- |
| One input path: `fentry:input_event` -> ring buffer; no fallback chain | The loader has no second lane; the attach refusal vocabulary is the only alternative output |
| Kernel floor 6.6 LTS; no 6.5-and-older, no legacy systems | `kernel_floor_verdict` (unit-pinned) + the attach pre-flight |
| No X11, no legacy display lanes | The overlay is layer-shell only; there is no X11 code to drift back to |
| Lifecycle verbs only: attach (root, once per boot), on/off (user), detach | `src/commands/` — there is no daemon to run instead |
| The tap is passive: no device grab, no `/dev/input` access, no udev | The eBPF program never opens a device; the injection lane is ONE explicit virtual pointer (uinput, absolute axes + BTN_LEFT) |
| Key PRESSES AND RELEASES only (A-Z; F1 left the domain with the terminal edit lane, night-masterclass-5); autorepeat dies in-kernel; no key text ever persisted | The in-kernel filter (`src/ebpf/filter.rs`, the M2 value law) + the ring record shape; zero storage code exists |
| The config file (`~/.config/zenictra/zenictra.toml`) is the ONLY runtime state | Nothing else writes to disk — `src/config.rs` is the only writer, and the drag-save regenerates it |
| Lockdown, BTF, bpffs refusals are classified and named | `AttachError` — every refusal names the cause and the fix |

## The estate laws

| Law | Enforcement |
| --- | --- |
| No serde anywhere first-party | deny.toml (root resolve, by name) + scripts/gates/check-dep-bans.sh (every lock, reachability) + gate-keepers section 8 |
| crates.io-only sources; yanked denied; wildcards refused | deny.toml + audit.yml (the hard CI verdict) + build.sh [5/5] (the advisory local step) |
| The release lanes are tag-gated and owner-owned: no agent bumps, tags, or publishes | release.yml's strict v-semver tag law, crates-io.yml's parity gate, and the no-bump law the commit gate polices |
| The release signer is pinned by fingerprint, or the release ships checksums-only | release.yml's fail-closed SIGN-CI import + assets/gpg/ (the pinned maintainer identity) |
| The guest kernels change only through the pin table | supermassive-e2e.yml's sha256-pinned foreign artifacts + the frozen GA pockets |
| Every kernel claim rides the KVM matrix | supermassive-e2e.yml: the full battery on the 6.6/6.8/head legs, the refusal witness on the 5.4/5.15/6.1 legs |
| No resource claim without the contract session | resource-contract.yml (the RRC-VERDICT sentinel); the first-contract ceilings are calibration-open, tightened from the measured ledger, never by wish |
| The stable/nightly boundary: the root lane never enters the nightly path | The detached ebpf workspace; `build.rs`'s nested lane is the only crossing, and it is env-cleaned and pinned |
| Version mirror: root Cargo.toml version == ebpf version; MSRV == the stable pin | gate-keepers section 4 |
| Versions move only through the one sanctioned bump tool; between bumps the root equals every own-version sibling manifest and lock | scripts/dev/version-to.sh (the write, owner-run) + scripts/gates/check-version-parity.sh at gate-keepers section 12 (the read-only arm); the bump's regression batteries ride gate-keepers section 13 |
| Every shipping build rides a named, parity-checked alias — never a bare `cargo build --release`; each alias's -C codegen tokens equal the release matrix leg's | .cargo/config.toml (the pro- family) + scripts/gates/check-release-parity.sh at gate-keepers section 11 (the alias/matrix optimization-tier contract) |
| File modes: 644 everywhere, 755 only for shell scripts with shebangs | gate-keepers section 2 |
| The python estate is source, never bytecode (no `__pycache__`, no `.pyc` in the tracked set) | .gitignore (the zylaxion rule) + gate-keepers section 2 (the tracked-bytecode sweep) |
| SPDX headers on every code/config/doc file: one expression (AGPL-3.0-only OR LicenseRef-Commercial), the canonical copyright form, exactly one identifier line; every *.sh carries the OS line | gate-keepers section 3 |
| Manifests name this tree (package names, bin name, repository URL) | gate-keepers section 5 |
| Lowercase zenictra everywhere (the ZENICTRA_* identifier family excepted) | gate-keepers section 6 |
| English-only tree: Latin palette, no emoji | gate-keepers section 7 |
| Pinned toolchains: stable 1.98.1 for the root, dated nightly for the ebpf crate | rust-toolchain.toml files + gate-keepers section 1 |
| CI is unfiltered: every push burns every lane | The workflows carry no path filters |
| Action pins are release-commit SHAs, freshness swept with honest skips | The checkout/cache pins across the workflows + scripts/gates/check-actions-pins.sh (gate-keepers section 9; every occurrence verdicts on its own sha, an upstream-nonexistent sha is the UNKNOWN verdict and blocks in every mode, warn default blocks only on a known-stale verdict) |
| The fuzz include law: every path-included fuzz source stays crate-import-free | fuzz/Cargo.toml's shape contract + the fuzz.yml precheck |
| The miri admission law: filesystem/kernel-ABI tests stay outside the audited families or carry the named miri ignore | scripts/lib/miri.sh (the MIRI_AUDIT_MODULES boundary) + the cfg_attr(miri, ignore) discipline |
| The weekly lock refresh ships as a pull request, never a push; the lane never lingers | maintenance.yml (validate + ship) + scripts/ci/ship-dependency-lane.sh (auto-merge armed, green merges, red closes); lane-janitor.yml + scripts/ci/lane-expiry.sh close an unresolved lane past its 24h window and scripts/ci/lane-janitor.sh sweeps the branch |
| Commit time runs its own gate: the version mirror, the staged permissions law, the pin sweep advisory | .githooks/pre-commit -> scripts/gates/check-commit-gate.sh, self-installed by gate-keepers section 0 |
| The master identity is owner-approved and frozen for the project's lifetime: no redesign, no regeneration, no reinterpretation; only technically necessary conversions that preserve the identity | docs/MASTER-ASSET-GOVERNANCE.md + gate-keepers section 10 (the three hash lanes over IP-EVIDENCE/ plus the byte-identity of the frozen master with its active copy) |
| Two registries, different bytes by design: the sidecars pin the live assets/ estate, the evidence manifests pin the provenance record | assets/signature.* + IP-EVIDENCE/manifests/ (the digest-refresh ritual, assets/tools.md; the one recalculation recipe, scripts/dev/generate-evidence-manifests.sh) |

## The honesty laws

| Law | Enforcement |
| --- | --- |
| No claims without proof — behavior changes ride the proof battery | .github/workflows/proof.yml runs scripts/proof/ on every push |
| What a lane cannot measure, it SKIPs with the reason named — never a faked number | the resource contract and supermassive engines' honesty discipline (the SKIP rows name the missing instrument) |
| A row states the fact it proved, not a smiley | The Ledger discipline (pr_report.py) |
| What a lane cannot prove, it says in its own docstring | The proof modules' honesty notes |
| Audit docs are dated records — superseded laws get named, not silently rewritten | The KERNEL_COMPATIBILITY floor history section |
| The zero-drop verdict is arithmetic, not luck: the ring's burst capacity is derived from single-sourced constants and every storm's demand rides under it (night-frontier-Z1) | src/ebpf/ring.rs (the shared constants, #[path]-included by the ebpf crate) + the storm battery's construction row (sm_storm.py, source-grep pinned) + the kani lane's ring-capacity family |
| The touch wire is machine-checked whole-space: the frame shapes, the wheel band, the BTN edge, and the books over every legal interleaving (night-frontier-Z1) | The kani lane's touch-frame and touch-books families (src/ebpf/kani_proofs.rs, .github/workflows/kani.yml) |
| The tap's per-event kernel budget is counted and measured: the xlated straight-line instruction count beside the kernel's own run-time clock, the margin labeled conservative (night-frontier-Z1) | The tap battery's budget rows (sm_tap.py: bpftool prog dump xlated + bpf_stats_enabled, armed and restored) |
| The syscall economy of one touch is exact: K = 3 syscalls per complete touch lifecycle — two whole-frame writes (144 B down, 96 B lift) and one clock_nanosleep, nothing else on the device fd (night-frontier-Z2) | The syscall economy battery (sm_economy.py: the player spawned under the stock strace, the counting window anchored on the trace itself, the per-event-write and split-frame drifts both FAIL rows) |
| The verifier's admission cost is pinned per kernel leg per push: the processed-instruction count read from the pinned program's own fdinfo, cross-checked against the bpftool row's program, inside a labeled engineering band (night-frontier-Z2) | The tap battery's verifier rows (sm_tap.py: bpf(BPF_OBJ_GET) on the estate's own pin + /proc/self/fdinfo's verified_insns, the fd closed after — the LTS-drift signal published every push) |
| The environment-survival claims are instrumented, not architectural: input churn around the tap (plug/unplug rounds, a keyboard destroyed mid-press) on every seat, and one REAL ACPI S3 freeze/thaw with a hold carried across it on the guest legs (night-frontier-Z3) | The survival battery (sm_survival.py: the churn and mid-press rows with the dropped ledger bracketing both, the S3 row's four thaw claims — same object ids via the pins' own fdinfo, the post-thaw delivery, the held touch's BTN_TOUCH lift on the wire, the ledger at zero — riding the supermassive lanes; the guest's S3 gate in zenictra-init.sh arms ZENMASS_SUSPEND only where the kernel's own power surface proves out; the local dry-run's controls in scripts/dev/dryrun-survival.py) |
| The atomic-save law is storm-proven, not reasoned: a crash mid-save leaves the old bytes or the new ones, never torn, never missing — the drag-save lane SIGKILLed at randomized offsets, every landing judged (night-frontier-Z4) | The crash battery (sm_crash.py: the product's own edit verb and virtual-pointer drag driving Config::save, the byte-equality judge with every failure shape dry-run locally, the stranded-temp census published per run) |
| Every lifecycle verb's syscall spend is a pinned closed set — attach, on, off, detach — under an unfiltered strace: a dependency smuggling a new syscall name into a verb is red the push it lands (night-frontier-Z4) | The allowlist battery (sm_allowlist.py: the pinned core from the product's source contract, the environment-open categories as observed notes, the closed set against everything else; the parser and classifier dry-run locally) |
| The verifier admission cost is pinned per kernel LINE with a tight band, not a wide ceiling: drift between pushes is red the push it moves, and an unpinned kernel line is red as its own forcing row — a new LTS cannot land silently (night-frontier-Z5) | The drift battery (sm_drift.py: the uname-keyed pin table, +-4 bands, the forcing row; the pins carry their provenance) and the living ledger (VERIFIER_DRIFT_LEDGER.md, rebuilt by scripts/dev/build_drift_ledger.py — quotes only what the GitHub API returned, refusals included) |
| The latency physics of one press is pinned per kernel line: the propagation chain kernel-stamped at both ends (the injected keydown's stamp to the down frame's stamp, the input core's own clock — the press and, on a hold bubble, the release), and the decomposition under the straced twin (the wake, the decision, the write cost, the deliver slice — each an independently measured difference), with the domain witness (the stamps ride the monotonic clock, proven by inclusion) and the two-bridge closure row; the naive sum identity is refused as tautological (night-frontier-Z6) | The latency battery (sm_latency.py: the untraced window's kernel-domain pins, the straced window's slices, the calibration-open pin table whose pins land from the first green run's readings) + the local dry-run (scripts/dev/dryrun-latency.py) + the living ledger (LATENCY_PHYSICS_LEDGER.md) |
| The sustained half of the zero-drop law carries its number: the consumer's own drain floor is measured live per kernel line (the whole-window rate of the storm's own letter stream, saturated by the pacing) and pinned with a band — a drift below the band is red the push it moves, and the paced ladder (40/80/160 keys/s) holds the delivery whole with the dropped ledger flat (night-frontier-Z7) | The storm battery's knee rows (sm_storm.py: the drain floor judged against the uname-keyed knee table, calibration-open until the first green run's readings are baked) + the local dry-run (scripts/dev/dryrun-storm.py) + the living ledger (DRAIN_KNEE_LEDGER.md) |
| The witness tax of the tap's presence is pinned per kernel line: the cost the host's own input path pays for the tap being attached (the fentry dispatch and the in-kernel filter the host's write(2) on /dev/uinput now carries), measured as the pair-spanning w_r interval attached against detached through the product's own verbs in one ABBA window — the level contrast kills a linear envelope exactly, the far pairing is the pure drift meter (level minus far = 2R), the gates refuse a past-ceiling reading, a drifting window, and an unstable phase, and a NEGATIVE reading is published as the noise-floor finding, never a red (the tap cannot make the host's path faster; a negative is the noise's shape, never physics — the first live round's own lesson) (night-frontier-Z9) | The witness battery (sm_witness.py: the ABBA walk over the standing plane, ending attached — the leave-standing law; the pins baked from the first green runs, each with its provenance) + the local dry-run's controls (scripts/dev/dryrun-witness.py: the planted-tax model caught RED by the real judge, the flat and negative models green, the ABBA algebra exact to the microsecond) + the living ledger (WITNESS_TAX_LEDGER.md) |
