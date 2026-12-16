<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-independent-4 — the uaccess grant, the v3-only contract, and the registry lane made real

Task: the owner's five mandates, restated — the machine setup era
opens before the owner ever runs the tool locally ("masuk tahap
total infra dan fondasi dulu sebelum gue benar benar coba sebagai
owner"): the uinput grant moves to the udev uaccess rule (no
hardcoded usernames anywhere in the scripts — "ini project public
personal tapi siapa tahu ada user lain pakai juga"), the release
output collapses to the one x86-64-v3 package ("hanya support linux
amd64/x86_64 v3 aja ... output rilisnya cuma package itu"), the CI
must prove the tool works before a local run is even attempted
("bukti di CI apakah zenictra run perfectly"), the install lane
carries the one-click posture the sibling already has ("infra setup
one click install-on-my-machine script, bump versi, deps maintenance
update"), and the release ships with the full checksum and signature
estate (b3sum, sha512, shake256, asc) under the owner's secrets.
Verify complete works or gimmick — every claim below carries its own
evidence, and the one structural bug this hunt found is named with
the proof that caught it.

## Foundation re-audit (the session-check questions, answered)

- gitconfig identity: the sandbox carried "Z User" / z@container
  again (the session resets it every time) — reset to
  rezky_nightky (oxyzenQ) / 130107241+oxyzenQ@users.noreply.github.com
  before any work, and every commit below is authored and signed off
  by that identity (the pre-commit hook re-proved the mirror and the
  staged-mode law on every commit).
- The standing tree (commit 145308c, release v0.2.0) was cloned
  fresh at depth 1 and its live CI verdict queried from the GitHub
  API before anything changed: twelve Dragon Guard lanes green on
  the standing head (CI, CodeQL, Fuzz, Gate-keepers, Miri, Proof,
  Security Audit, Resource Contract, Supermassive, Supermassive E2E,
  Cross-Arch Parity, PR Hygiene). The inherited state is healthy;
  the parity baseline is real.
- The parity baseline re-measured against the sibling: the release
  lane already carried the full asset estate (sha512sum, b3sum,
  shake256, the GPG detached .asc lane on the owner's secrets), the
  pricing and the contact rows match (the zylaxion tiers,
  oxyzenQ@proton.me), the kernel floor is the 6.6 law in code, the
  serde ban is enforced by name in deny.toml and by reachability in
  check-dep-bans.sh, and the proof battery (pr_window, pr_tap,
  pr_click, pr_inject, pr_png, pr_report on headless sway) already
  runs the owner's no-3 demands in CI. The gaps this task closes
  are named below — nothing invented, nothing padded.

## The hunt's headline finding (the gimmick the fleet hid)

The crates.io publish lane was structurally dead and every standing
gate was green anyway — exactly the class the owner's
"verify complete works or gimmick" rule exists to catch:

- `cargo package` packs the crate, but cargo's package walk cannot
  carry a nested package — the registry tarball shipped WITHOUT
  ebpf/ entirely (proven: the packed extract carries zero ebpf/
  files, while `cargo package --list` silently skips them).
- The verify build inside `cargo publish` therefore panicked in
  build.rs (the manifest-pinned ebpf/rust-toolchain.toml does not
  exist in the extract) — the first tag would have gone red, and
  the lane's own header claimed the bootstrap covered it.
- Neither the release lane nor the publish lane has ever run (the
  repo carried no tags before this task), so the defect had no
  chance to surface.

The fix is the zylaxion ebpf-prebuilt shape, ported to zenictra's
laws (commit `f5ca974`), and its proof is local, complete, and
reproducible: the packed extract builds a COMPLETE, RUNNING
zenictra binary on the plain stable toolchain with bpf-linker
absent from PATH — `zenictra 0.2.0` printed, then re-proven at
1.0.0-alpha.1 after the bump. The publish tarball is 196,569 bytes
(1% of the registry cap).

## What landed (one task, one commit, the hook live)

1. `a54ec15` — the /dev/uinput uaccess grant: the rule file
   (KERNEL=="uinput", TAG+="uaccess"), the installer's step [5/6]
   (install, reload, trigger only the uinput device, modprobe
   best-effort, the getfacl verification hint), the uninstaller's
   grant removal, the injector's refusal rewritten to the rule
   recipe, the tests re-pinned, and the docs sync — README, FAQ,
   SECURITY (which also loses two stale lines: the 6.1 floor ->
   the 6.6 law; "no udev rules" -> the uaccess grant), the attach
   unit's header, the proof scripts' ledger comments. No username
   is hardcoded anywhere in the lane; the grant is logind's, for
   the active seat user, scoped to the session.
2. `417a253` — the v3-only release contract: the release matrix
   drops its v4 leg, the publish inventory expects the v3 asset set
   only, the byte-wise-only v4 verification arm is gone (every
   artifact is now execution-proven on the runner), the v4 and
   below-v3 aliases retire from the alias estate, the parity gate
   carries the one leg, the installer refuses a pre-v3 host loud,
   and the README gains the CPU-floor line in the project
   contract. v3 is the only shipping tier; a v4 CPU builds the v3
   shape (v3 is a capability subset of v4).
3. `f5ca974` — the registry lane becomes real: the one-writer
   regenerate script (schema 2, blake3 pins for the object and the
   ebpf/ tree), the dual-lane build.rs (the lane selector is one
   fact — does ebpf/Cargo.toml exist; a checkout keeps the nested
   nightly source-build, a registry extract stages the
   manifest-pinned object with size-pin and ELF-structure
   verification and loud refusals), the parity battery as
   wholesale-gate section 13 (ELF sanity, the pins vs disk, the
   tree-hash staleness killer, the phantom-pin killer, the BTF-free
   CO-RE posture, the version mirror), the pinned reference b3sum
   1.8.7 in the bootstrap, the stable-only publish verify in
   crates-io.yml, and the include allowlist that carries the
   prebuilt lane plus the vendored wlr layer-shell XML (the live
   extract finding: the wayland-scanner macros panic without it —
   everything the compile-time surface names must ride the
   tarball).
4. `fbc0676` — the v1.0.0-alpha.1 release cut: the sanctioned bump
   lane moved the version mirror (root, ebpf, fuzz manifests and
   every own-lock entry), the CHANGELOG ledger carries the task
   verbatim, and version-to.sh learned to ride the prebuilt lane it
   now stales (the stale pin detected on the half-bumped tree,
   auto-refreshed through the one-writer regenerate, re-verified by
   the parity gate — the zylaxion night-dinner-8 shape).
5. This record — the dated audit the carry names; the commit that
   lands it closes the task.

## What was proven (the evidence, not the claim)

- The udev rule file parses as a udev rule (systemd's udevadm
  verify shape) and installs with the 644 contract; the ACL
  behavior itself is a logind property a headless CI runner cannot
  seat — the rule's semantics ride systemd-logind's documented
  uaccess contract, and the installer's verification hint
  (getfacl /dev/uinput) is the owner's own one-line proof on a real
  desktop. Stated plainly: the rule is planted and removed by the
  lanes; the ACL materialization on a seated session is the
  designed behavior the owner's REV 5/6 law already specifies.
- The v3-only contract: check-release-parity.sh holds the alias/
  matrix -C token equality for the one leg; the release lane
  executes `--help` on the artifact it ships (the runner CPU
  carries the v3 baseline).
- The registry lane: the extract build proof above; the parity
  battery green on every commit; the publish tarball at 1% of the
  registry cap; the version mirror triple (root / ebpf / prebuilt
  manifest) enforced by two gates and the commit hook.
- The bump lane: the version-to batteries stayed green through the
  prebuilt-ride port (24 + 11 fixture verdicts), and the bump's own
  run auto-refreshed the lane it staled (the live output is in the
  task record).

## What this task deliberately did not do

- No version bump beyond the owner's named 1.0.0-alpha.1, no tag
  cut by the lanes themselves (the tag is the owner's move; this
  task's record ends at the tree, the push, and the watch).
- No new proof lanes invented where the fleet already carried them:
  the floating-window, tap, click, and performance demands ride the
  existing proof battery and supermassive suite — re-verified
  standing, not rebuilt.
- The softprops/action-gh-release pin is one refresh behind the
  action's latest SHA (the advisory sweep's honest report); the
  estate pin law is owner-owned, so the sweep reports and waits.

## The first release cut (the tag exposed two more latent lanes)

The first `v1.0.0-alpha.1` tag was the crates.io and release lanes'
FIRST live execution ever (the repo carried no tags before this
task) - and it surfaced two latent defects the standing board could
never see:

- `scripts/release/wait-for-ci.sh`: the embedded poll parsed the
  runs API with an f-string that carried escaped quotes inside its
  expressions - a syntax error on every CPython (backslash escapes
  are banned inside f-string expressions; pre-3.12 bans the bare
  quote too). The lane had never executed anywhere before the tag.
  Fixed by hoisting the subscripts out of the expressions; the
  fixed script's first live verdict is the honest red on the
  broken tag itself, then green on the repaired cut.
- The release asset enumeration collapsed its list with
  `tr '\n' ' '`, so the upload input received ONE space-joined
  pattern, matched nothing, and `fail_on_unmatched_files` refused
  the release (the build, the binary verification, and the GPG
  import had all succeeded - the lane died at the upload). Fixed to
  the zylaxion multiline-output shape (one path per line through
  the heredoc delimiter form) plus an empty-inventory refusal.

The recovery is the honest one: the red tag was deleted (one minute
old, zero consumers, no release object ever created - the draft
step had refused), the fixes land on main with this record, and the
tag re-cuts on the repaired head so the release the owner verifies
is built from the tree that carries the fixes.

## The second live run (the gate's own semantics)

The re-cut tag ran the fixed script and hit the gate's SECOND
latent defect: it counted every Dragon Guard run on the tagged
commit - including the tag-event lanes that run IN PARALLEL with
the gate (Release, the publish itself) - so the board could never
be all-green while the gate still polled, and pending runs were
read as failures (conclusion None into the bad bucket). The proven
sibling shape is one lane: the branch CI (ci.yml) on the tagged
commit, matched by workflow path, with pending classified as a
wait and only completed non-success as a verdict. The gate now
carries exactly that, its first live verdict is the honest GREEN
on the repaired head, and the crates-io.yml contract text says
what the gate actually watches.

## The end-to-end verification, and the one recovery cost

The release lane's green run on the repaired tree (run
49465932170) built the complete asset set, and the dist artifact it
published was verified end to end with the lane's own bytes:

- sha512sum -c: OK; b3sum -c: OK; the SHAKE256 digest recomputed
  byte-identical to the pinned field;
- the detached signature verifies Good against the pinned
  maintainer key (primary fingerprint 42A3798A67CAA831A6B3A926
  9877FF11433117A3, the SIGN-CI subkey the release lane pins);
- the archive carries the flat invariant (binary + LICENSE +
  README.md at root, nothing else) and the binary answers
  `zenictra 1.0.0-alpha.1` on an x86-64-v3 host.

The one recovery cost, named honestly: the first cut's crates-io
failure led this session to delete the PUBLISHED release to free
its tag for the re-cut - and GitHub's released-tag-name protection
then locked the name permanently (re-creation declined for
annotated, lightweight, and API-ref shapes, while fresh names - a
non-v probe and an unused v-pattern probe - are accepted; both
probes were deleted immediately). The v1.0.0-alpha.1 tag can only
return by the owner's hand: re-create it at 837869893e941b03476f
6d5d9793c1c9a58479c43431e41b1a440720d407a8ed (the head whose board
is 13/13 green and whose crates-io gate is the fixed, live-proven
shape - both tag lanes were already proven green on the
identical-content tree), or sanction the next prerelease and the
tree is ready for it as it stands. The session's error: the
crates-io publish was recoverable by fixing its own two latent
defects first; the release deletion traded a recoverable red for a
locked name. The lesson rides the record so the next tag cut
verifies its lanes before touching a published release.

## The alpha.4 cut (the session's continuation: the push, the watch, the recovery)

The machine-setup law re-proved at session start: the sandbox reset
the gitconfig identity again — re-established to rezky_nightky
(oxyzenQ) / 130107241+oxyzenQ@users.noreply.github.com with the
owner's fine-grained PAT (the API's own verdict: authenticated as
oxyzenQ, contents write on zenictra), and every commit below rides
that identity with the commit gate live.

The pending night-signature-advanced-1 tree (three commits, the
annotated alpha.4 tag among them) pushed to main for real:
44ea941..936e112, the tag object byte-identical on both sides, 28
Dragon Guard runs on the head. The board: twelve green lanes, the
Release lane green with the full five-asset estate published, and
two honest reds — the tag lanes' first execution on the signature
tree surfaced two latent lanes:

- crates.io publish: the verify build died at build.rs:82 (couldn't
  read build/vcs.rs, exit 101). The include allowlist predates the
  stamp suite: the tarball's build script names five
  #[path = "build/..."] modules it does not carry, and the pinned
  fingerprint (build/gpg.rs's and src/ebpf/attest/mod.rs's
  compile-time include_str!) misses one line behind. The fix ports
  the sibling's exact include shape (build/*.rs +
  assets/gpg/pinned-maintainer-fpr.txt; the armored key stays a
  repo-side lane on the fail-close law), proven locally by the
  registry lane's own standard: the packed extract builds a
  complete running zenictra 1.0.0-alpha.4 on plain stable with
  bpf-linker absent from PATH — -V renders the masked matrix
  status=verified, sig renders the ladder with the honest exit
  contract (the tarball's D5 row fail-closes to the no-VCS-evidence
  state the sibling's law documents; a tarball carries no
  .cargo_vcs_info.json under the include-list regime, and the
  armored key's absence reports no-key, never a guess).
- Gate-keepers: the lint quad returned the honest pair. First the
  sig-class gate's ::error line tripped the yamllint 120 law
  (138 > 120) — red on an otherwise green board; the message hoists
  into two assignments, the emitted verdict text byte-identical.
  And the step's bash -e order died at yamllint, masking the SECOND
  failure one command behind: the pinned codespell 2.4.3 flags fpr
  in 27 places across the stamp suite (build/gpg.rs, the attest
  policy, the tests). fpr is the GPG --with-colons field the sign
  lanes parse (/^fpr:/ is the protocol's own string, unrenamable)
  and the fingerprint shorthand the suite's comments ride — the
  word joins the project-vocabulary ignore list beside
  bpffs/evdev/uinput, the estate's own precedent for domain terms.
  Both fixes ride main as commit 3c41fcc (the commit gate re-proved
  the mirror and the staged modes on it, and the pinned quad runs
  clean on the fixed tree: actionlint 1.7.7, yamllint 1.38.0,
  codespell 2.4.3).

The recovery law held where alpha.1's lesson taught it: the release
object exists, so the tag is final — no re-cut, no deletion (the
locked-name cost is named in this record). alpha.4's registry leg
is therefore honestly absent: the version never reached crates.io
(the idempotency probe's 404 is the record), the GitHub release
stands with its verified estate, and the registry leg rides the
next sanctioned cut packaging from the fixed include list. The
record rides CHANGELOG.md's alpha.4 section.
