<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Audit — night-cyberblade-1 (2026-12-20)

The owner's ask had two halves: make a crates.io install of zenictra
carry its commit id (and answer whether that needs a VCS), and make
the docs' realtime claims true by recording the owner's live
Waydroid acceptance run. The mature reference named was zyntralium,
whose published tarball names its own HEAD exactly. This is the
dated record: the live finding, the root cause, the fix, the two
foreign-sha poison paths the simulation caught beyond the ask, and
the honest list of what was verified on this machine.

## The live finding

The published zenictra-1.0.0 tarball, downloaded from
static.crates.io and listed byte for byte, carries no
`.cargo_vcs_info.json` at all — so a `cargo install` build had no
git, no vcs document, and the version report's `Build:` line
answered `unknown`. The controls, same instrument: serde-1.0.219
and zyntralium-80.8.1 both carry the document, and zyntralium's
`sha1` field equals this machine's clone of its HEAD
(`a0885bda0a3fa52224d9c8c85c45460af073bf50`) exactly. The code side
was never the gap — the chain and its parser shipped in the v1.0.0
tarball itself (`build/vcs.rs` rides it); the publish was.

## The root cause

This repository's git object format is `sha256`
(`git rev-parse --show-object-format`; the tag ids are 64-hex).
Cargo's VCS discovery rides libgit2, which cannot open sha256
repositories, so `cargo package`/`cargo publish` from this tree
silently skips the vcs document. A four-probe matrix on cargo
1.98.1 (a toy crate per row) pinned the physics:

| Probe | Shape | Verdict |
| --- | --- | --- |
| E1 | sha256 repo, no include list | no vcs document in the tarball — cargo skips embedding |
| E2 | sha1 repo, no include list | the document rides, carrying the true HEAD sha |
| E3 | sha256 repo, authored `.cargo_vcs_info.json` listed in `include` | refused: "invalid inclusion of reserved file name" — cargo reserves it |
| E3' | the same, renamed `release-commit.txt` | rides the tarball |
| E4 | sha1 repo, `include` not naming the document | still rides — cargo appends it regardless of the allowlist |
| E5 | sha256 repo, authored file `include`-listed AND gitignored | rides — cargo's git-blind walk packages include-listed files even when ignored |
| E6 | sha256 repo, untracked extra file, no `--allow-dirty` | packages clean — no dirty refusal applies when cargo cannot see the repository |

The answer to the owner's question, then: the installer needs no
VCS. The `.git` directory never rides the tarball; the commit id
must be carried into it — cargo does that natively only from a
checkout its libgit2 can open (zyntralium's lane), so on this
sha256-format repository the publish lane must carry it itself.

## The fix — the authored registry lane

- The publish lane writes the exact release commit id into
  `assets/release-commit.txt` (the new `--write` mode of
  scripts/gates/check-package-vcs.py; the workflow step sits ahead
  of the size gate). The file is include-listed and gitignored at
  once: it rides the tarball through cargo's git-blind sha256 walk
  (probe E5) and never the index — the commit it names is already
  pinned by the tag.
- `build/vcs.rs` gained the chain step that reads it on a registry
  extract, and the shared normalizer's hex band widened to 7..=64 —
  40 hex is a sha1 object id, 64 hex is what this repository's
  commit ids actually are.
- `check-package-vcs.py` rewritten dual-lane: the native vcs
  document on a sha1 checkout, the authored carrier on this one —
  when both ride they must agree, and both must name the checkout's
  HEAD. The night-focus-1 `--check-repo` hard requirement of a
  SHA-1 checkout is retired: it could never pass on this
  repository and would have kept every future publish red. The
  probe matrix above is why the requirement was wrong, not merely
  inconvenient.

## The repo-root law (two poison paths the simulation caught)

The full registry-lane simulation (extract the packaged tarball into
a clean directory, `cargo build`, `-V`) answered its first run with
`Build: local-linux-amd64-gnu (9a45240-dirty)` — a FOREIGN commit
with foreign dirt, not the release's `ed75ca6`. The extract
directory had no `.git` of its own, so git's discovery walked UP
and answered the enclosing repository of the build host. Two real
poison paths, both closed:

- **The enclosing-repository stamp.** A user whose home is a
  git-managed dotfiles repository — the standing shape among this
  tool's own audience — builds the registry extract inside their
  home's repository; a bare `git rev-parse HEAD` answers their
  dotfiles commit, and `git status` answers its dirt. The law:
  `git rev-parse --show-toplevel` must equal the package root (the
  package root IS the repo root, the documented convention the
  rerun wiring already assumed), or the git probes answer nothing
  and the chain falls to its registry steps. The git, dirty, and
  gpg probes all pass under it now.
- **The ambient CI env stamp.** The ported chain's `GITHUB_SHA`
  step would name a third-party runner's OWN commit whenever
  someone installs zenictra from the registry inside their own
  workflow — ambient CI identity, not package provenance. This
  repo's own lanes always build from git checkouts where the first
  step answers anyway, so the env step never decided anything
  legitimate; retired.

`build/gpg.rs`'s signature classifier takes the same guard first:
a registry extract inside a foreign repository now answers its
honest `no-vcs` state instead of naming the foreign HEAD's
signature state. The D5 registry verdict law itself is unchanged —
fail-closed, by design.

## What was verified on this machine (the honest list)

- The probe matrix above (E1-E6), on rustc/cargo 1.98.1.
- The standalone build.rs suite (`rustc --edition 2024 --test
  build.rs`): 21 rows green, including the widened normalizer band
  and the authored-document parse tests.
- The real package: `check-package-vcs.py --write` authored the
  carrier with the checkout's HEAD
  (`ed75ca61f1f05da8788c0c04cd81094294707aeff173d800acb4369d38aac5c3`),
  `cargo package --locked --no-verify --allow-dirty` shipped it in
  the tarball, and the gate's default mode matched the tarball's
  carrier to HEAD. The size gate re-ran green on the same tarball
  (376495 bytes, 3 percent of the cap).
- The full registry-lane simulation on the packaged tarball:
  extract into a clean directory, `cargo build` (the ebpf-prebuilt
  registry lane, stable toolchain only, 30 s), `./target/debug/
  zenictra -V` — and the second run, under the repo-root law,
  answered `Build: local-linux-amd64-gnu (ed75ca6)`: the exact
  release commit, clean, no foreign sha, no dirt.
- NOT run here: `build.sh check-all -q` inside the two-minute local
  budget — the sandbox has no eBPF source-lane prerequisites (the
  dated nightly pin and bpf-linker), and the rule says let CI carry
  the heavy lifting; the proof battery and the KVM matrix are CI
  instruments by design. No A/B benchmark applies: this change is
  build-time provenance and documentation; the runtime bytes' logic
  is untouched.

## The owner's acceptance run, recorded

2026-12-19, the published v1.0.0, Waydroid on amd64 through the
libhoudini translation layer, Free Fire. The owner ran the real
thing on the real target:

- A bubble planted over the run-sprint button and bound to `a`:
  press `a`, the character runs — holds to the keyup, exactly the
  hold contract.
- Fire and jump bubbles behave the same way.
- The letter passthrough obeys the tap-passive law: a focused text
  field (the in-game chat) receives the letters, so the owner
  disables the bubbles to type. Expected by law, observed live.

This closes the gap the README carried as "the compositor's
consumption of the injected pointer (the owner's desktop
acceptance)": the run happened, the consumption is real, and the
README, the credibility ledger, and this record now say so. The
scope stays honest — an owner's dated run on one host, not a
re-runnable CI instrument; the CI battery still proves what it
proved, and the KDE seat row is untouched.

## The landing — the same session continued (2026-12-20)

The tree above landed on origin/main as `1f5d7f2` (a fast-forward
from `ed75ca6`, pushed by the owner's fresh PAT after the prior
token expired). The owner then asked the only question that
matters about a provenance claim: does it work, or is it a
gimmick. The battery re-ran on the exact landed commit, and
every row answered green:

- The standalone build.rs suite: 21 rows green on the landed
  tree, zero failures.
- The authored carrier: `--write` authored
  `1f5d7f2f868757e244e62add0a9a330d6d1326ef03712d3807ed52d053f2bd0e`
  (the exact landed HEAD), `cargo package` shipped it inside the
  tarball, the gate's default mode matched the tarball's carrier
  to HEAD, and the size gate answered green (383498 bytes, 3
  percent of the cap).
- The full registry-lane simulation, both lanes. The clean
  directory extract (the registry install shape) built and
  answered `Build: local-linux-amd64-gnu (1f5d7f2)` — the exact
  landed commit. The poison-path lane — the extract planted
  inside a foreign git repository whose own HEAD awaited the
  leak — answered the same `(1f5d7f2)`, clean: no foreign sha,
  no dirt. The repo-root law held on the landed tree.
- The CI board on `1f5d7f2`: thirteen runs, all completed
  success — zero pending, zero red.

The landing also surfaced two facts, recorded here because
they decide the owner's next move:

- **Why 1.0.1 never published.** The v1.0.1 tag push on
  2026-12-19 ran the publish lane at the tag's own tree
  (`ed75ca6`), and it refused at the OLD `--check-repo` step
  with `Cargo VCS discovery requires a SHA-1 checkout for this
  publish lane; found sha256` (run 50525209160) — the exact
  requirement this session rewrote the gate to retire. The
  registry confirms the consequence: 1.0.1 is a 404 on
  crates.io, max_version 1.0.0. The old gate was not merely
  inconvenient; it had already kept a real release red.
- **The owner's move, stated plainly.** The tag sits on the
  pre-lane tree, and a tag event runs the workflow from the
  tag's own tree — so re-pushing v1.0.1 as-is re-runs the OLD
  lane and refuses again. To publish 1.0.1 with its commit id:
  re-cut the tag on the landed tree (delete and re-tag; the
  parity law already holds, the manifest is 1.0.1), or let the
  carrier start with the next version's tag forward. One
  honest caveat: the `CRATES_IO_TOKEN` secret has never been
  reached by any run so far — the old refusal sat upstream of
  the publish step — so its presence is untested.

## What deliberately did not change

- The published v1.0.0 tarball: crates.io history is immutable; the
  lane starts naming commits with the next tag the owner cuts
  (1.0.1 is tagged but not yet published; the publish lane carries
  the carrier from this tree forward).
- The repository's sha256 object format: migrating to sha1 (the
  true zyntralium-parity lane, where cargo embeds natively and the
  authored carrier becomes redundant) is an owner-owned,
  identity-rewriting move — reported here, not executed. The dual
  lane covers both futures: sha1 checkouts verify through the
  native document, and a migrated repo revives that step untouched.
- The D5 TAMPERED-by-design registry verdict (VERIFY_RELEASE.md's
  contract): the commit SIGNATURE cannot be verified without the
  `.git` the tarball cannot carry; the commit ID now riding the
  tarball changes the Build line, never the sig ladder.
- The oxyzenQ-77ADC multitouch architecture the owner sketched after the
  Free Fire run (one virtual pointer's design limits under
  simultaneous touches): noted by the owner, deliberately out of
  this task's scope. This record carries the acceptance evidence
  that motivates it. Update (2026-12-20): oxyzenQ-77ADC landed as
  night-cyberblade-2
  ([audit-night-cyberblade-2.md](audit-night-cyberblade-2.md)), and
  the owner's beta run answered the consumption split the same
  night — every point on the wire, Waydroid's input path capped at
  ~2 simultaneous touches. The scope boundary above stands as this
  task's record; the architecture and its validation are the
  successor's.
