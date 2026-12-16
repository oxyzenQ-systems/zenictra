<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# Audit — night-infra-1 (2026-12-15)

The owner mandated the machine-setup estate at the zylaxion maturity:
the one-click install-on-my-machine script, the version bump
machinery, the dependency maintenance update — the standard family
shapes, sized to this tree's truth. This record is what landed, what
was verified for real on this host, and what was deliberately left
to the owner's machine.

## What the owner asked for, and where it landed

- The build shapes named (the build-from-source law, the zylaxion
  night-dragon-maintenance-3 standard): `.cargo/config.toml` carries
  the pro- alias family — pro-native-gnu (the host dev tier),
  pro-linux-amd64-gnu (the portable baseline),
  pro-linux-amd64-v3-gnu / pro-linux-amd64-v4-gnu (the two release
  matrix legs) — and the root Cargo.toml gains the profile estate
  ([profile.release] at fat LTO + codegen-units 1 + strip, the alias
  profiles inheriting it unchanged). No script lane rides a bare
  `cargo build --release` anymore.
- The parity contract's enforcement seat
  (`scripts/gates/check-release-parity.sh`, gate-keepers section 11):
  each release matrix leg's -C codegen tokens in the alias must equal
  release.yml's matrix rustflags — the target-cpu tier AND the
  -Wl,-z,now full-RELRO hardening token.
- The one-command installer
  (`scripts/package/install-on-my-machine.sh` + `uninstall.sh`, the
  zejtron family shape): CPU-level detection picks the
  parity-checked alias, the binary lands in /usr/bin/, the systemd
  estate lands with it — `assets/zenictra-attach.service` (the boot
  oneshot that plants the tap every boot; NOT a daemon) and
  `assets/zenictra-handover.{path,service}` (the first-login
  hand-over that re-runs the attach so the boot pins land owned by
  the desktop user).
- The version manager (`scripts/dev/version-to.sh`, the zylaxion
  shape adapted) + its ux palette (`scripts/lib/ux_palette.sh`):
  one command moves the root manifest, every own-version sibling
  manifest, every sibling's own Cargo.lock, the README version
  surface (probed honestly), and the CHANGELOG ledger.
- The after-the-fact arm (`scripts/gates/check-version-parity.sh`,
  gate-keepers section 12) and the two regression batteries
  (`scripts/dev/test-version-to-changelog.sh`,
  `scripts/dev/test-version-to-sibling-scan.sh`, ten fixtures each,
  gate-keepers section 13).
- The ledger adoption: CHANGELOG.md migrates to the family's ledger
  format (the `## [Released]` list, each release's own section, the
  running cycle under `## [Unreleased]`).
- The doc surface brought current: the maintenance handbook (the
  version ladder, the gate-keepers sections 11-13, the release
  moves), the README (the alias law, the installer, the uninstall),
  CONTRIBUTING (the layout law, the version-drift law), the docs
  index and NOTES pointers, and this record.

## What was verified on this machine (the honest list)

- The full wholesale gate run: all 13 sections green, first run
  after the wiring — including the three new sections.
- The release-parity gate: green on its first run, both legs —
  v3 and v4 aliases share release.yml's exact
  `-C target-cpu=... -C link-arg=-Wl,-z,now` tokens.
- The version-parity gate: green — root, ebpf/, fuzz/ manifests and
  every lock agree at 0.1.0.
- The changelog carry battery: 24 passed, 0 failed. The sibling-scan
  battery: 11 passed, 0 failed.
- The bump, end-to-end, on a scratch copy of this exact tree
  (`v0.1.0 -> v0.2.0 --tagline "the machine setup estate"`): the
  root manifest, both sibling manifests, the root lock, and the ebpf
  lock all moved and were verified per entry; the fuzz lock's
  two-speed resync ran its honest online pass after the offline
  pass reported a cold index entry; the README probe reported no
  version surface (the expected steady state); the ledger line and
  the `[v0.2.0]` section were written and the night-infra-1 entry
  carried out of `[Unreleased]` verbatim, byte-checked. The copy
  was discarded; the shipped tree still carried 0.1.0 at
  smoke-test time — the real bump below closes the cycle.
- The alias build, for real, on this host: this host classifies as
  x86-64-v4 — the same detection the installer runs — and
  `cargo pro-linux-amd64-v4-gnu --locked` finished in 55.73s and
  produced the 1.6 MB stripped binary at its own profile seat
  (`target/x86_64-unknown-linux-gnu/pro-linux-amd64-v4-gnu/`);
  `--help` answers.
- The installer, run for real on this host: steps [1/5] (the eBPF
  prerequisite check — already satisfied), [2/5] (CPU detect: v4),
  and [3/5] (the alias build, idempotent rebuild in 0.03s) all
  passed; the run stopped honestly at [4/5] — this sandbox carries
  no root password, and sudo refused, exactly as designed. The
  /usr/bin seat and the systemd enable steps are the owner's
  machine's run, not this container's.
- The dependency maintenance update, run for real through the one
  recipe: all three tracked lock surfaces refreshed (root, ebpf/,
  fuzz/) — zero packages moved, every lock already at its latest
  MSRV-compatible versions (the tree was bootstrapped fresh; one
  root dep sits behind latest by MSRV discipline, named by cargo
  itself), and `cargo check --locked` ran clean on the checked
  tree.
- What is NOT verified here and stays the owner's/CI's seat: the
  live systemd enable on a real boot (no systemd runs in this
  container; the units land byte-for-byte the zylaxion lineage with
  this tree's names), the GitHub-rendered look of the pushed
  README, and the live CI verdicts on the pushed head.

## The closing move (the owner's mandate named it)

After the records land, the first real release is cut by the
version manager itself — `./scripts/dev/version-to.sh v0.2.0
--tagline "the machine setup estate" --commit` — the tool's first
production run on its own tree: the manifests, the locks, the
ledger line, the detail carry, and the release commit, one
command. No tag is pushed (the tag is the publish call, the
owner's trigger on the release lanes).

## The estate-honest differences from the zylaxion shapes

- No prebuilt eBPF lane: the tap object is source-built at build
  time, never committed — so the installer runs the bootstrap when
  the eBPF lane is missing, and the bump stales no committed
  artifact and regenerates nothing (the zylaxion bump's prebuilt
  refresh step has no counterpart here).
- No compile-time build-label subsystem: the aliases carry no
  env.ZENICTRA_BUILD stamp (no `Build:` line in -V); the parity
  contract is the -C token set, nothing else.
- The README carries no version surface: the bump's probe reports
  the no-surface verdict honestly instead of claiming a rewrite
  that did not happen.
- The installer's next-steps block names the ONE account permission
  `on` asks (the uinput group) — this tree's own law, absent from
  the zylaxion shape (a sound tool asks nothing of the account).

## The out-hunt findings (what the standing gates caught before the ship)

The wholesale run over the staged estate caught three port-borne
defects before any commit carried them — the gates earned their
keep on their own landing night:

1. Three all-caps name banners (the version manager, the two new
   gates) rode the zylaxion shape: zylaxion's name-case law
   codifies an all-caps banner-title exception for scripts/ files;
   zenictra's section 6 carries no such exception (the stricter
   shape), so the banners were rewritten name-free (the two
   batteries had already dodged the same law by naming the tool,
   not the project).
2. The ported ux palette carried no shebang at 755: zylaxion keeps
   its lib at 644 (sourced, never exec'd); zenictra's mode law
   forces every .sh to 755 WITH a shebang. The shebang landed
   (sourcing past a first comment line is a no-op).
3. The bump's output strings printed the arrow glyph: zylaxion's
   language gate is a blocklist (the arrows block is legal there —
   its own version-to.sh prints 38 of them); zenictra's section 7
   is an allowlist (the Latin palette + box-drawing only), so the
   port's 31 arrows were swapped to ASCII `->` before they could
   ship. The batteries never assert on the glyph (their awk
   verdicts read structure, not decoration) — the re-run went
   24/24 and 11/11, and the end-to-end smoke on a scratch copy
   was repeated green.

## The commits (the micro-commit ledger)

1. `f02d4f1` — the alias estate: the config, the profiles, the
   parity gate, section 11.
2. `00ae9b0` — the installer estate: the one-command script, the
   uninstaller, the three systemd units.
3. `c4d8457` — the version manager: the bump, the palette, the
   parity gate, the two batteries, sections 12-13.
4. this commit — the records: the ledger adoption and the
   night-infra-1 entry, the doc surface, this record, the pointer
   chain.

## The deliberately-unchanged laws

- No tag pushed: the v0.2.0 bump is the cut, not the publish —
  the release lanes (release.yml, crates-io.yml) fire on the
  owner's `v*` tag, which this cycle does not push.
- No Rust source change, no dependency requirement change: the
  Cargo.toml diff is the profile estate only; the locks refreshed
  to zero drift.
- The weekly maintenance lane (maintenance.yml) and pr-hygiene
  expiry sweep stand as committed — the deps ride the same
  recipe they always did.
- The installer keeps no mode flags (one machine, one posture,
  the family shape); the portable lanes stay the release tarballs.
