<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cybermaster-3 — the audit record (2026-12-30)

The owner's asks, as the night received them: (1) verify precision
works or is a gimmick - honest, complete, proven, never
over-engineered; (2) the tool-chain probe - test a commit first, and
if a vendor's `Co-Authored-By` rides it, disable it and test again;
the commit shape is the owner's own; (3) every CI name carrying
"Dragon Guard" becomes "oQs Guard"; (4) the minimum and the default
Rust become 1.101.0, understood from its release notes and applied
where optimal; (5) the GitHub release page left to GitHub's natural
default, nothing authored; (6) the docs synced and the CI watched to
its last row. Every claim below names what it was checked against.

## 0. The session check and the tool-chain probe

The sandbox had been recycled in part: the clone and its git
configuration survived, the home directory did not (no toolchain, no
credential file). The credential was re-injected into git's store
(never echoed, never in a remote URL), the push permission read back
from the API, and main fast-forwarded to the owner's release commit
(`47daca1`, v80.0.0-alpha.1). The hooks inventory: the repo's own
two shims under `core.hooksPath=.githooks`, nothing else - no
`prepare-commit-msg`, no template, no wrapper, `GIT_EDITOR=true` the
only `GIT_*` variable. The probe through the repo's own gate: a
commit carrying the planted vendor line was refused with HEAD
unchanged and the line named; the owner's shape landed with both
trailers parsed. The gate this estate has carried since the night
before is the disable, and it held on a recycled sandbox.

## 1. oQs Guard

The rename touched the LIVE tree only - 45 replacements over 27
files: the eighteen workflow names, the one job that carried the
fleet's name (the CodeQL analyze job), the header comments, the
scripts that name the fleet in prose or in a wait message, and the
live docs (README, FAQ, the GLOSSARY entry with the rename's date and
lineage, MASTER-ASSET-GOVERNANCE, VERIFY_RELEASE's lane name). The
dated records keep the old spelling.

Read before a byte moved: the repository's two rulesets require
exactly one status check, "build.sh check-all -q" - a job name, which
does not move - and the renamed CodeQL job is not a required check;
the release gate (`wait-for-ci.sh`) matches runs by workflow PATH,
never by name. yamllint, actionlint and codespell (the gate lane's
own lint quad, installed here at the CI's versions) read clean on the
renamed workflows. The fleet's lanes ran green under their new names
the same night.

## 2. The release page is GitHub's own default

The owner saw the v80.0.0-alpha.1 page and called it dirty: a title
that repeated the tag, a body that repeated the title and carried
the tagline and a verify paragraph. The ask: leave GitHub's natural
default.

The workflow step now hands both to GitHub: `name` omitted and
`body` omitted, `generate_release_notes` set - the action's own
default title is the tag (read in the pinned action's source at its
pinned SHA: the name is the input or the tag) and the notes are
GitHub's "What's Changed" block with the Full Changelog compare link.
Nothing else in the lane moved: the draft-then-publish shape, the
flags, the asset enumeration and upload, the immutable publication,
the publish gate.

Proven on the release itself: GitHub's generate-notes endpoint
(read-only) answered for this repository's tag with the tag as the
name, one "What's Changed" row (the weekly lock refresh, the
repository's one pull request) and the Full Changelog link. The
already-published page was set to exactly that shape through the
releases API - title and notes only, the two edits an immutable
release permits - and read back: five assets, the prerelease and
immutable flags unchanged. The lane itself runs only on an owner's
tag, so the next tag is its own proof; docs/VERIFY_RELEASE.md now
states the page's shape.

## 3. Rust 1.101.0

The release notes were read whole (the releases.rs page for 1.101.0,
released 2026-12-24) and each item weighed against this tree.

- **The pairing law, kept**: `rust-toolchain.toml`'s channel and
  `Cargo.toml`'s `rust-version` both read 1.101.0 (gate-keepers
  section 4 reads the pair intact); the dated nightly the eBPF crate
  rides does not move.
- **The hazard the bump exposed, closed.** Thirteen workflow steps
  and three musl target-add lines carried the stable version as a
  literal: a bump was a sixteen-file sweep, and a lane left behind
  would have added the shipping target to the previous toolchain.
  Every lane now reads the pin through one line,
  `scripts/ci/stable-pin.sh` (the file that owns the pin; a file
  that names no channel is a red, never a silent default); the
  release recipe and the installer's musl step read the same line.
  Proven by running the lanes' exact command shape here: the script
  printed 1.101.0 and rustup installed that toolchain and its musl
  std. The manifest comment that promised a two-file bump is true
  now.
- **The verifier in lockstep.** Kani compiles this crate with the
  rustc its bundle carries, and cargo refuses a crate whose
  rust-version is newer than that rustc. Kani 0.68.0 (September
  2026) carries a 1.100 nightly - below the new MSRV; 0.69.0 (the
  first 1.102 beta) clears it. The pin and its bundle cache key moved
  together, the reason written beside the pin. None of 0.69.0's
  breaking changes touch this tree: 36 plain proof harnesses, no
  contracts. The Kani lane read GREEN on the new pair.
- **The formatter moved with the toolchain.** rustfmt 1.101.0 lays
  the arguments of a macro invocation whose first argument carries a
  doc comment one per line; `src/ebpf/kani_proofs.rs` carries
  sixteen. The tree follows the pinned formatter: reformatted, the
  token stream proven identical before and after (the digest of the
  file with every space, tab and newline removed matches), every
  harness name the lane pins still resolving, 478 lines under the
  600 cap.
- **Proof on the toolchain**: `cargo test --locked` read 517 passed,
  0 failed, 9 ignored with zero warnings - warnings are denied at
  the manifest, so the build itself proves none of 1.101.0's
  borrow-check and lint tightenings bites (the new
  `let_underscore_drop_guard`, the match-guard and slice-index
  rules, the deprecated `vec::from_elem`, the attribute-ambiguity
  errors); clippy clean under `-D warnings` on every target; the
  eBPF crate's fmt clean on its nightly; `build.sh check-all` green
  (audit and deny skipped honestly - not installed here);
  gate-keepers sixteen of sixteen; the lint quad clean.
- **Evaluated from the notes and deliberately NOT adopted**:
  `profile.trim-paths` (the reproducible lane's `--remap-path-prefix`
  pair works and is proven by the fleet; the stabilized setting trims
  differently and would move the shipped bytes - the owner's call);
  `#[optimize]` (the tap's body is pinned by instruction count);
  `<[T]>::split_once`, `cast_slice`, `CStr::display` (no call site
  they simplify); `build.profile` / `install.profile` (the alias law
  stands); `-Cembed-metadata` (cargo's to adopt).
- **One line left for the owner's hand**: the comment in
  `ebpf/rust-toolchain.toml` still names the previous stable.
  Editing it staled the prebuilt lane's tree pin (the pin hashes the
  whole `ebpf/` tree), and that lane's host-independence law forbids
  a foreign rebuild here; the edit was reverted and the maintainer's
  regenerate ritual on the maintainer's host refreshes it.

**The fleet's verdict (`304dae7`, read to its last row):** ALL
THIRTEEN LANES GREEN on the Rust 1.101.0 bytes, under the fleet's
new name - CI (the new rustfmt), Kani (0.69.0), Miri, CodeQL, Proof,
the Reproducible Release Chain, arm64, the E2E battery with the
write row green on all five seats (27, 47, 35, 26, 20 us against the
calibrated band) and the witness tax at 0, -1, 2, 0, 1.

## 4. Findings reported, not silently fixed

- `ebpf/rust-toolchain.toml`'s stale comment (section 3): the
  owner's ritual.
- The release workflow's own proof waits for the next owner's tag
  (section 2).
- The witness tax's upper edge: tonight's unbiased readings top out
  at 2 - calm; the observation the previous night recorded stands.
- ruff's pre-existing findings and the docs index gap the previous
  nights named stand as the estate's own tasks.

## 5. The fleet

Every push of the night was verified against `origin/main` before
the next began. The windows the superseding pushes cancelled are
never called green. This record rides the night's recording push;
its window is watched to every seat's last annotation row.
