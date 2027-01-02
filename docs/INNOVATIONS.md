<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# The innovation ledger

The estate's depth inventory. The README carries the contract
narrative and [RULES.md](RULES.md) carries the law inventory; this
file carries the DEPTH ledger — every deepening move the estate has
made, the instrument that proves it, and the honest status of
everything else. It exists so that research never walks a road the
estate has already refused, and so that a reader who arrived through
a fragment can see at a glance what is proven, what is deferred
awaiting the owner's word, and what is refused for good.

The discipline the ledger runs under (the mariana rule): depth is
PROOF, not features. An innovation qualifies only if it deepens what
already exists — no new verb, no new flag, no new surface — and
lands with an instrument that can FAIL. An idea that cannot re-run
its own proof is marketing, not depth; an idea that widens the
surface is an expansion, not a deepening, and belongs to a major
version the owner alone decides. Every landed row below states its
instrument and the day its verdict last ran.

## Landed (proven, with its instrument)

### night-critical-estate-2 (2027-01-02) — the provenance redesign: identity embedded once, authenticity verified outside, SHA-256 everywhere

The owner's engineering standard for release identity, executed
against this tree; the inventory and every verdict are in
docs/audit-night-critical-estate-2.md.

1. **One canonical identity and one structured owner mark** - the
   identity strings defined once (`src/info/identity.rs`, the
   package facts read from the manifest's own environment) and
   embedded as a binary record with a trailing SHA-256 in the
   allocated ELF section `.oxyzenq.owner`, written by the build
   script through the same two source files the crate compiles.
   Instrument: `readelf -S`, `objcopy --dump-section`, and the
   independent reader `scripts/release/inspect-owner-mark.py`
   over the real stripped, LTO'd musl artifact; nineteen unit pins;
   the release lane asserts the section and the canonical identity
   on every shipped binary. The first release build proved the
   lesson: an unreferenced static is dropped by the linker, and the
   `#[used]` attribute is what keeps the mark in the file.
2. **Plain identity surfaces** - `-V` states the build facts, the
   toolchain (the rustc, the eBPF nightly, the bpf-linker, stamped
   at build time), the owner, and the running executable's SHA-256
   (computed only on request); `sig` states the mark's state, the
   same facts, the D4 row - the embedded eBPF object's SHA-256
   against the digest the build stamped over it, PASS only on a
   match - and the three external verification commands, exit 0
   when the mark is intact and D4 passes. One row per fact, one
   geometry; no "Official Build", no AUTHENTIC or TAMPERED verdict
   a binary issues about itself. Instrument: the reported digest
   equals `sha256sum` of the same file on the release artifact, a
   flipped bit of the embedded object turns the D4 row to FAIL and
   the exit to 1, both asserted (the lane and the unit pins).
   Corrected at night-critical-estate-13..15; the audit's section 7
   records the owner's corrections.
3. **Retired, each for a named reason** - the XOR-masked identity
   layers, the FNV-1a fingerprints, the BLAKE3 anchor with its two
   hand-written implementations, the build-time GPG engine, the
   tap-object gate the LOADER refused on (a hex string in the same
   binary; the D4 row stays, the attach-time gate does not), the
   lockfile fingerprint nothing read, the BLAKE3 chain over the
   attestation log, and the three-lane checksum manifests.
   The blake3 dependency is gone; the hand-rolled SHA-256
   in the settings seal delegates to the standard sha2 crate.
   Instrument: the mutation proofs recorded in the audit (each
   retired gate's replacement caught its planted fault), the full
   test suite, the wholesale gate sweep.
4. **The trust chain moved outside the binary** - the release lane
   verifies an annotated, GPG-signed tag under the owner's pinned
   primary fingerprint and binds it to the built commit (six live
   cases with a throwaway key: one pass, five named refusals),
   writes each archive's `.sha256sum` sidecar and signs the archive
   with the dedicated release-signing subkey in the build job alone
   (the subkey's fingerprint is pinned; a missing secret, a wrong
   fingerprint, or a failed signature fails the release — ten live
   cases with a throwaway subkey in
   scripts/dev/dryrun-release-signing.sh), and in the release job
   verifies every `.asc` with the tracked public key, mints a
   GitHub artifact attestation over the archive and its sidecar, and
   verifies it with the GitHub CLI before publishing. Instrument:
   the release workflow's own steps; the consumer's recipe in
   docs/VERIFY_RELEASE.md.

### night-latenight-1 (2027-01-02) — the grant is the attach's own work; udev, systemd, and the setup ledger retired

The owner's two-command contract, `sudo zenictra attach` then
`zenictra on`, made true by construction.

1. **The attach-owned /dev/uinput grant** — one POSIX ACL entry for
   the invoking user, written through the kernel's own xattr record,
   read back byte-exact, and proven by a real open AS that user in a
   forked child (a `setfsuid` from 0 clears the DAC capabilities, so
   the kernel's arithmetic for exactly that identity decides). The
   codec mirrors `posix_acl_valid` and carries an exactness law: one
   capability changes, every other entry keeps its effective rights.
   Instrument: the codec pins + the real-kernel round trip on a
   tmpfs file (byte-exact storage, EINVAL on a malformed record) +
   the proof lane's grant step on the runner's own node (arm,
   `test -r -w` as the user, getfacl, the idempotent re-attach, the
   revoke, the refusal, and the granted user's own EPERM when it
   tries to alter the node's ACL — the owner law, `set_posix_acl`).
2. **The retired plumbing, named and swept** — the uaccess rule, the
   boot oneshot, the login hand-over pair, and the `setup` ledger are
   gone from the tree; `doctor` names what a machine still carries
   with its removal recipe; the installer and the uninstaller sweep
   it. Instrument: the doctor pins; the installer's and the
   uninstaller's own `bash -n`; the proof lane no longer chmods the
   node. The record of WHY is the owner's journal: the hand-over unit
   was refused by systemd at parse time and looped every twenty
   seconds, and the uaccess grant hinged on a seat no runner has.
   See docs/audit-night-latenight-1.md.

### night-engrave-1 (2027-01-01) — the copyright year names 2027; the exit verbs inside the sub-box

Two asks on the year's first day, each with its instrument.

**1. The year moves as one atomic estate.** The holder's claim
reads 2025-2027 everywhere — the 451 file headers, the `-V`
report's line and its three verbatim pins, NOTICE, the trademark
record, the README footer, and the header gate's canonical pin — in
one commit, because the gate pins the exact form and a half-swept
tree is a red gate. Two digest surfaces pin the bytes the sweep
touched, and each moved through its lane's own law: the prebuilt
manifest's tree pin re-derived with the regenerate script's own
listing function over the real b3sum 1.8.7 (first proven against
the pin it replaced), and the IP-EVIDENCE manifests regenerated by
their one recipe (three lanes, the frozen master byte-identical).
The instrument: the header gate, the parity gate, the evidence
gate — all three green locally with the pinned tool and in CI.

**2. The exit verbs ride inside the sub-box.** The owner's word:
"the close and turn-off-zenictra buttons should be put into the
sub-box, not above the footer copyright; for position keep
center." The content's last group is now the EXIT GROUP — its own
smooth seam (a rule separates groups, like every group), the
parting guide, then `close` and `turn-off-zenictra` as CENTERED
body rows: they scroll with the content (the viewport guard owns
them — a verb scrolled out of the stage fires nothing), each
centering its span on the panel's true midline, the footer's
centering law following the verbs into the body; and on the
owner's follow-up the body's section titles (MAIN, ADVANCED,
MASTER) ride that same absolute midline. The footer holds
the two identity rows alone and no rule of its own: the gap line
that once stood between the verbs and the version rows left with
the verbs (the viewport's floor bar is the seam; a second bar a
row under it would read as a doubled line). Two latent findings
closed in the same pass: the height band's floor had drifted from
its own arithmetic since the fifth footer row (300 promised a
two-row viewport and delivered 20 px; recomputed from the two-row
footer, 238 delivers it), and the window paint's gap-band pin had
bounded an EMPTY range since its first cut (its footer top was
computed with the viewport's own formula) — it reads its fourteen
pixels now. The instruments: the exit-group pin (the verbs are the
estate's last cells, centered), the rule pin's exit seam and its
real footer-range check, the sketch pin's label sequence, the
scrolled paint probes (the theme gradient and the crystal cut on
the verbs at the scroll's ceiling), the min-height band pin.

### night-frontier-Z20 (2027-01-01) — the second estate: the blackhole field's laws under Kani, whole-space

The owner approved the depth menu's first lane: the scene's
strongest named claims moved from sampled pins to solver-judged
law — every pixel of the pins' own stage cells and every attitude
pair the f64 square holds, machine-checked — the overlay's FIRST
seat under the verifier (the lane until this night proved the tap
and the wire alone).

**1. The shared-predicate law.** The field's coordinate arithmetic
— the radius `d` and the see-saw's `u`/`v` pair — is extracted
whole into `seesaw_args`, pure, and the painter reads it through
the same call: the proofs ride the EXPRESSIONS THE PAINTER READS,
never a re-derivation (a harness arithmetic that could drift
behind the product is an instrument that naps on the real thing —
the Z19 law). Byte-identical by the existing whole-grid pins (the
replica sweeps, the mirror, the rendered bytes), which now guard
the extraction too.

**2. The five laws, solver-judged** (each a harness on its own
leg — the void's law one corner per leg — each able to fail on
the shipped object, every push). The
scope was measured into shape over five CI rounds, and the root
cause has a name: the SAT solver cannot cross a MULTIPLIER MITER
with a symbolic bound — the squared radius's bound is itself a
product of the symbolic pixel, the classical wall for bit-blasted
arithmetic, unbudged by solver swaps and by the root and
exponential brackets the earlier rounds tried. The corpus
discipline the floor family taught is the answer the lane took,
and the round that isolated the cause read the durations whole:
the old families prove in one to three minutes a leg, the MIRROR
(pure coordinate arithmetic, no field, no models) in six — the
pipeline's own price for a float miter, and every field walk is
a stack of them. So the lane takes: one field walk per point,
TWO points per law (the deepest and the edge, named in the
calls with a sanity assert that reds the leg the day a point
drifts out of its region), the stage cells and the points
LITERAL so every bound is a constant, and the two named brackets
— the root and the exponential, each sound by the superset: the
shipped functions live inside their brackets by IEEE's own
tolerance and by the exponential's own sign — on all four
field-calling laws, replacing verifier model machinery the
rounds measured past every cap, on the pinned verifier's
experimental `-Z stubbing` lane. The root's bracket completed
the design the wide leg starved for: its square is itself a
multiplier miter over the symbolic candidate, the legs' own
times scaling with the argument's width — so the void corners'
literal arguments ride named constant root ranges (the
correctly rounded root of each corner's exact squared radius,
padded eight ulps, both ends constants), the miter deleted at
its widest. What stays symbolic is what the
laws actually claim: the WHOLE attitude square (the bounds law
partitioning it honestly — the finite box symbolic, the NaN and
infinite corners literal), and the mirror, which never enters
the field, proving against the real transcendentals under the
default solver, keeping all three.
The region cuts carry a half-pixel margin so no rounding sliver
can name a pixel the field's own guard does not (the exact
boundary pixel and the whole-grid sweep stay with the pins):

1. **The hole is black at every attitude** — any pixel whose
   center sits at least half a pixel deeper than the ramp's
   start answers exactly 0.0 for EVERY attitude pair the f64
   square holds (garbage and NaN included: the field answers
   before it ever reads the attitude). The pins sampled four
   rolls on the shipped stage; the legs walk the named points
   under the whole square, each call carrying its sanity
   assert.
2. **The void is exactly black beyond every field** — past the
   ring's band and the glow's five reaches by at least half a
   pixel, off the line's halo band: exactly 0.0 (not a sub-byte
   tail — nothing), whatever the attitude; a NaN attitude's
   pixel walks the leg too (the off-axis test rides the negated
   comparison), the max law dropping its arms. The pins sampled
   the cells' corners; the legs walk the corners — the void's
   deepest points, the only off-axis points in the set, their u
   and v two-term combinations of the symbolic attitude and so
   the field's deepest miter — at every attitude, one corner per
   leg under the carve-out, the pair in one instance having
   outmeasured the wall and the carve-out both. The split fed
   the shipped corner inside nineteen minutes; the wide twin
   alone still starved, and the root's bracket completed the
   design for it — the corners' literal arguments ride named
   constant root ranges, the product miter deleted.
3. **The arms are exactly nothing past their fifth fold** — ON
   the axis, inside the halo band, past the eased cut's fifth
   e-fold, with the ring and the glow half a pixel dead beyond
   their own edges: exactly 0.0, whatever the attitude. The line
   cut rides the axis arithmetic exactly (u and v carry no
   root). The pins sampled the wide stage's axis at rest; the
   legs walk both cells' folds at every attitude.
4. **The weight is bounded everywhere** — the named points of
   both cells, the attitude square partitioned and named: the finite
   box (components under 1e300 — everything short of the
   overflow cliff) walks symbolically, and the cliff's far
   corners — the NaN pair and the infinite pair — walk as their
   own literal rolls. A finite weight inside [0, 1] for all of
   them: the guards cut the dead regions, `f64::max` drops a NaN
   arm or glow, the clamp holds both edges. The pins swept the
   shipped stage at rest; the law's real content is the
   never-NaN half, and that is the guards' and the max law's
   own.
5. **The rest line mirrors the coordinates** — at the rest
   attitude, the pixel mirrored about the stage's middle row
   reads the same squared radius and the same along-axis offset,
   with the across-axis offset exactly negated, through the
   field's own shared arithmetic, over every pixel of both named
   cells. The geometric half of "the rest line is level".

**3. The honesty row, stated.** What this lane CANNOT prove is
named, not hidden: the ring's ramp values, the glow's curve and
the line's arms cross `cos`/`exp`, and the verifier's own float
models treat those as ranged over-approximations (a fresh value
per call — read from the verifier's own source at the 0.69.0
tag), so a byte-equality THROUGH them is not a thing the solver
can state. The byte-exact layer stays where it lives
(backdrop_tests_5: the whole shipped grid swept against the
independent replicas, the mirror, the rendered bytes) on the
host's deterministic libm. Two instruments, two scopes, both
named. The kill-matrix class for the six legs:
BY-CONSTRUCTION-ON-LEG, every push (the assert is in the leg and
the leg evaluates the shipped field — a guard shrunk, a constant
widened, the clamp or the mirror arithmetic moved reds the leg it
broke).

Instruments: the Kani lane's scene legs (one harness per leg,
the family split the floor corpus taught after the first run's
measurement; src/overlay/scene/kani_blackhole.rs pinned by name
in .github/workflows/kani.yml) + the extraction the proofs and
the painter share (window_fields.rs's `seesaw_args`) + the
existing whole-grid pins (test/overlay/backdrop_tests_5.rs)
unchanged — the runtime lanes ride untouched (no shipped behavior
moves; the stage build, the paint and the wire are
byte-identical).

### night-frontier-Z19 (2027-01-01) — the kill matrix: the fleet's own guard dogs, drilled live

The owner approved the depth menu's meta-proof lane: sm_mutate
proves the image mutation-minimal against the kernel's own
verifier, and every battery's dry-run proves its judges bite
their fixtures — but no lane had drilled the META-claim, that the
instruments bite the PRODUCT, not only their fixtures. A guard
dog that salutes fixtures but naps on the real thing is theater —
the one refusal this estate holds above all others.

The battery (sm_kill.py, riding the full lane after the BTF
surface): it builds its own estate (an absent plane, then a real
attach — the load lane's own work), asserts the standing state is
honest (the record's seal and the live pin agree), then plants
one REAL product-level mutation per law family and demands the
shipping instrument refuse it:

1. **The tampered seal record** — one hand edit of the product's
   own evidence file (the last record's seal rewritten to a
   planted digest): the drift battery's agreement judge refuses
   with both values named; the log restored byte for byte, the
   agreement green again.
2. **The foreign pin on the real plane** — one stray pin
   planted on the estate's own plane through bpf(2) (the only
   lane bpffs accepts — a regular open(2) create is refused by
   the filesystem itself; the estate's ABI law holds for writes
   the way it holds for reads): the floor certificate's plane
   judge refuses it against the ELF's own declaration; the
   restored plane holds exactly what the ELF names.
3. **The mutated image's seal** — a one-instruction mutant of the
   REAL tap object (the inert 64-bit constant the filter's
   arithmetic rides, its immediate bumped by one — a change the
   verifier still ACCEPTS, so the drill reads a live admitted
   image), loaded through the mutate lane's own protocol with
   fresh maps: its prog_tag is NOT the estate's. The kernel's
   own digest over the admitted stream cannot be spoofed by a
   verifying image — any instruction change IS a different
   admitted image.

The rebuild-class rows carry their drill class in the matrix,
never a bare assertion: the echo window's slop constant (mutated
5 to 6 on this host, the pass_through pins RED, restored green —
drilled once, 2027-01-01) and the ring's construction number (the
Kani ring-capacity leg asserts the shipped constant equals the
construction number every push — a flip reds the leg by the
harness's own assert; by-construction-on-leg, named as such). The
pin-table centers are planted by the dry-runs' judge controls.

**The matrix** (the claim families, their catchers, where each
drill lives):

| The law | The planted mutation | The catcher | The drill |
| --- | --- | --- | --- |
| The seal chain (the log is the kernel's evidence) | an edited seal token on the real record | sm_drift's agreement row | LIVE, every push (sm_kill row 1) |
| The pin plane (the plane holds what the ELF declares) | a foreign pin on the real plane | sm_floor's plane row | LIVE, every push (sm_kill row 2) |
| The admission seal (the digest names the admitted image) | a one-instruction mutant of the real object, verifier-accepted | the kernel's prog_tag against the seal pin | LIVE, every push (sm_kill row 3) |
| The echo window's edges | the slop constant 5 to 6 (a rebuild) | the pass_through unit pins | DRILLED once on this host, red then restored green |
| The ring's capacity is the construction number | the capacity constant flipped (a rebuild) | the Kani ring-capacity leg's own assert | BY-CONSTRUCTION-ON-LEG, every push |
| The pin tables' centers | a drifted pin value | the live reading against the pin, and the derived arithmetic (Z18) | dry-run (the judges' planted reds) |
| The commit trailer law | a vendor trailer planted in a message | the commit-msg gate | the wired probe (unwired, it commits — the wiring is the gate) |

Scope, stated: the live rows drill the RUNTIME-visible mutations
(the log, the plane, the object); the rebuild-class rows name
their catchers with the drill class in the table, and a row whose
drill has not run is written as such, never as a claim.

Instruments: the live battery (sm_kill.py — the full lane, its
own estate built and dismantled, the drain residue row judging
behind it) + the local dry-run's controls
(scripts/dev/dryrun-kill.py: the tamper editor over planted logs,
the inert-constant finder against the real ELF, the fdinfo
reader's honest refusal) + the matrix above (this section).

### night-frontier-Z18 (2027-01-01) — the derived walk and the root window

The owner approved the depth menu's first two lanes: the Mariana
move (the derived admission cost — Z15's own named open end) and
the cheap sharpener (the root-lifetime certificate).

**1. The derived-walk law.** Z15's scope statement read: "The
cost table carries the same family shape and stays its own
instrument — a counted reading with a band, never a law." The
law that replaces the counted reading: the admission cost's
CENTER is arithmetic over the object the estate ships — the
tracked tap's instruction CENSUS (83 logical instructions, 88
slots, 5 ldimm64 pairs walked as one, 12 conditional jumps, 2
gotos — pure, re-derived from the ELF every run through the same
decoder sm_minimal's certificate rides) plus the family's WALK
EXPANSION (24 for the 7.x digest family, 31 for the 6.x — the
verifier's own re-walk over the image's branch structure, keyed
by the family digest the family law itself derives, baked from
the measured readings with the provenance in the table, never
typed from a model). The derived row judges EXACT — the family
evidence is exact (two 7.x builds and three 6.x lines all
answered their family's count) — publishes BEFORE the pin row,
and on a red ATTRIBUTES the move: the IMAGE moved (the census
differs from the census-at-bake — a program change moved the
walk; re-derive the expansion from a measured reading) or the
KERNEL moved (the census stands, the family's expansion no longer
explains the count — the drift, named). A new line of a KNOWN
family answers its expected cost PREDICTED before any pin exists
— the same forward reach the digest law carries, now for the
count. The pin row stays exactly as it was (the ±4 band the
gross sentinel, the forcing row the new-line discipline): the
tighter row reds first, and a band never widens around it.

**2. The root-lifetime certificate.** The privilege matrix's root
window becomes a pinned quantity: the attach verb's whole wall
life under the same stock trace the allowlist and floor rows
ride (no second instrument), the tracer's overhead inside it —
an upper bound on the untraced root window, named in the row.
CALIBRATION-OPEN by the Z4 law: the table starts empty, the first
run's forcing row publishes the reading, the pin is baked from
that measured green run. The band is sixteen wide, STATED FROM
THE MEASURED PHYSICS — the calibration harvest's own lesson: a
spawn-time reading under the tracer swings more than two-fold
with the seat's load (the same chaos runner read 110 and 51 ms on
two runs of one head, the RT guest 511 and 216 — the first bake,
a two-wide band around one reading, was noise, not law, and the
second run's red said so). Past FOUR TIMES the pin red (a REAL
growth — a blocking wait, a retry loop, a hung write rides past
seconds, not milliseconds: TIME the syscall counts cannot see),
under a QUARTER of the pin red the other way (the instrument
lost the window — a verb that exits before doing the load lane's
whole job).

Instruments: sm_drift.py `_image_census` + `_judge_derived_walk`
(the derived row, every full leg and the runner) + the dry-run's
controls (scripts/dev/dryrun-admission.py — the census against the
real ELF, the expansion arithmetic against every pin, and the
judge's every shape, 67 controls) + sm_allowlist.py
`_judge_lifetime` (the root-lifetime row, the full lane's own
walk) + the dry-run's controls (scripts/dev/dryrun-floor.py's
lifetime controls) + the living ledger
(VERIFIER_DRIFT_LEDGER.md's derived-walk section).

### night-cybermaster-6 (2026-12-31) — the LTS close is a refusal grammar, not a deprecation list; the release lanes verified end to end

- **A retired lane refuses with its fix named** - the owner's law
  (a retired spelling never loads as an alias; the config fresh,
  no legacy left) landed as a GRAMMAR: every retired shape is
  refused at the parse with the live word, the line, and the fix
  in the refusal text itself - the look spellings, the `mode`
  line, the `[global]` trio, the `[[canvases]]` table, the bare
  SHA-512 seal, the hash-less pre-unification file (the zen.toml
  migration deleted whole - a leftover old store is a stray the
  collision warning names, never read), the session layout's
  semicolon spelling and mode words. The refusals are the
  hardening the owner asked for: a wrong hand-edited or pasted
  value fails closed at the exact line on `zenictra on`'s console.
  Instrument: the refusal pins across the settings and config
  suites assert the exact refusal text (the fix named, the line
  named), plus `a_retired_zen_toml_is_a_stray_alone`,
  `a_pre_unification_bubbles_only_file_refuses_whole` (the
  refusal never writes), `a_legacy_bare_hash_seal_refuses_whole`,
  and `a_retired_mode_line_refuses_whole`.
- **The one-writer law closed its last bypass** - the keyboard add
  lane's bubbles-only save was an unsealed write whose crash could
  cost the whole settings estate; it rides `save_unified` now.
  Instrument: the one-writer pin suite over the unified file's
  bytes.
- **The release verified by its own four lanes plus one
  independent recheck** - the v80.0.0-beta.1 assets: the API
  digests, sha512, b3, shake256, the pinned-key GPG (exactly the
  pinned SIGN-CI subkey), the flat static archive, and the
  binary's own `-V` / `sig` / `doctor` surfaces read whole - with
  D3's self-hash RECOMPUTED outside the binary from the bytes on
  disk (it reproduces). Instrument: the review transcript in
  audit-night-cybermaster-6.md section 3, re-runnable line for
  line.
- **A lesson the CI caught that the compiler could not** - the
  trio's regex removal orphaned a unary `+` in two seat fixtures:
  valid to `py_compile`, a `TypeError` at import, caught only by
  the first Supermassive lane to actually run (the canceled waves
  in between never executed the code). The fix carried a
  whole-estate scan for the same shape and a module-import sweep.
  Instrument: the leading-plus scan + `exec_module` over every
  supermassive battery.
- **The close's own law caught the estate's own fixture — the
  enforcement is real, not a word** - one fix later the chaos
  lane planted its five-bubble row as a seal-less bubbles-only
  file and ran `on`, and the refusal the owner asked for fired on
  it: eleven probes red behind the player's own one-file-law
  words. The fix law the catch left behind: the batteries plant
  the way the product writes - sealed, through the one helper,
  with the look pins explicit (the style pin's own law extended
  to opacity; the proof fleet's calibrated bytes unchanged).
  Instrument: the Supermassive lane's own rows + the local plant
  verification (the seal recomputes, the look is the product
  default, mode 0600, no retired lane rides the plant, the proof
  fleet's default call byte-identical).
- **The crash battery's yardstick was the deleted lane — the
  restatement made the law STRONGER** - the torn-save battery's
  first reference cycle captured the boot-migration write, a
  lane the LTS close deleted, so the close red its own crash
  battery (and its raw restore poisoned two batteries behind
  it). Restated: the plant rides the sealed lane with the
  planted bytes read back from the disk, a NEW row proves the
  boot-writes-nothing law as bytes (the close's own law, now
  storm-tested), and the judge holds the two real streams -
  planted or saved, never torn. Instrument: the crash lane's
  own rows + the local sealed-plant verification.

- **The close's second read: an adversarial matrix over the
  production pair** - a temporary probe walked `Config::load_at`
  then `Settings::load_unified` (the two reads `zenictra on`
  runs) over 108 planted files, re-sealing every forgery so the
  VALUE fences were under test; ten shapes the law refuses were
  accepted (an unquoted or never-closed word, a quoted number, an
  unquoted seal, an opacity past 1.0 clamped in silence, a
  hash-headed key skipped, a repeated key winning as "the last
  one", the retired presets table accepted by the first reader) and
  one lane hung (a FIFO at the config path). Five commits closed
  them: the strict value reader (a backslash stays a backslash -
  the keyboard types one into a session name), the exact seal key,
  one spelling per key, the retired table refused by the bubble
  codec, and the ONE read fence (opened once, judged on the open
  handle, regular files alone; the planted directory 0700; a
  refused XDG redirect named). Instrument: the matrix reads zero
  and zero after; the pins assert the exact refusal texts; the
  fence pins run in child processes so a regression fails instead
  of parking the suite.
- **The release archive owns nothing** - the v80.0.0-beta.1 review
  found the runner's uid/gid (1001/1001) baked into the archive;
  the lane now packs every member root:root by number and a second
  invariant reads the owners back. Instrument: the identical
  command over the release's own three members reads 1001/1001
  before the flags and 0/0 after; the lane's own tag law refuses
  a hand dispatch on a non-tag ref, so the proof rode the next
  tag - v80.0.0-rc.1, whose published archive extracts 0/0 on
  every member (docs/VERIFY_RELEASE.md).
- **The close's third read: the shapes the writer never spells**
  - a fresh eighty-row matrix over the production pair (shapes
  beyond the second read's 108) found four accepted shapes: a
  negative-infinite opacity riding the floor's clamp, a negative
  parked place loading although the drag lane clamps every drop to
  the canvas, an empty `[[colors]]` slot and an empty
  `[[sessions]]` block loading as nothing. The clamp is the finite
  sub-floor value's alone, a parked place is a screen coordinate,
  and both array tables refuse an empty block at the header or
  the file's end that closes it. Instrument: the refusal pins
  (`the_shapes_the_writer_never_spells_refuse`,
  `a_parked_place_is_a_screen_coordinate_and_refuses_a_negative`)
  assert the exact refusal text and the legal shapes beside it.
- **Two walls the reference carries, ported** - the docs index is
  read against the directory (`check-docs-index.sh`: nine records
  and the dependency ledger were unindexed; a planted stale link
  refuses), and a secret or junk name on a TRACKED path fails the
  wholesale run (`check-tracked-names.sh`: the release recipe's
  `dist/` staging was ignored by nothing; a planted `.env` and
  bytecode pushed past the ignore with `git add -f` refuse).
  Instrument: both gates read red on the planted shape before
  they were wired, green on the tree after.
- **The labeled lanes in the reference's grammar** - the bytes
  of the reference binary were compared: `error:` and `!` lead
  the line, no program-name prefix anywhere. The renderer is pure
  with eight byte pins; the piped `--check-update` failure lane is
  byte-identical to the reference's. Instrument: the pins, and the
  byte comparison recorded in audit-night-cybermaster-6.md
  section 8.

### night-cybermaster-5 (2026-12-30 into 12-31) — the adaptive canvas made real and read back on a seat, the window's gap above MAIN, the owner's two lines, the laser pair named

- **The adaptive canvas is real, not a word** - the owner's law
  (zenictra is adaptive; nothing about the screen size is switched
  by hand; the canvas pills retired on that word) had one place it
  did not reach: the stored canvas's only functional reader was the
  first-run layout, and on a first run that canvas is always the
  base 1920x1200, so every panel got the base pad and a smaller one
  lost its lower arrow row off screen. A still-pristine pad now
  follows the output the compositor names at `on` - proportionally,
  every bubble on screen, the scene repainted, the sealed file
  written once - while a bubble the owner moved never re-scales and
  the stored canvas is a fallback for a silent compositor. No new
  verb, no flag: a lane inside `on`.
  Instrument: `config_tests_3.rs` (the base identity, the
  proportion, the reach on every canvas, the live-output verdict by
  the one canvas grammar, the pristine law) and the pristine
  battery (`scripts/proof/pr_pristine.py` through `nightproof.py`,
  the Proof lane and the arm64 whole-battery lane, every push): on
  the 1280x720 seat the file reads the pad at (80, 336) / (80, 432)
  / (153, 432) / (153, 336) for the canvas the player itself
  named, 5836 px of screenshot ink in the pad's box and 0 px at
  the base canvas's place, a second boot leaving 1182 bytes and the
  modification time standing. The battery's first live run failed
  closed (it had not planted the tap before `on`) and was fixed
  where it named - the instrument can fail, and did.
- **The gap above MAIN is an air, not a margin** - the owner's
  catch on the rendered window: MAIN stood the 3 px rule margin
  under the header's bar while the lower titles stood 19 px clear.
  The content opens with a lead (a rule slot's slack under its bar
  plus the row gap, 16 px), so the first row clears the header's bar
  by exactly the air a row keeps under any seam.
  Instrument: `the_first_content_row_clears_the_header_bar_like_any_seam`
  (MAIN's clearance measured equal to the seam's below it), the
  whole-window render read by eye, the proof battery's two click
  centers moved with the rows and pinned together.
- **The owner's two lines kept** - the parting guide names the
  turn-off verb again (the sketch's clause overran the body size
  tier by three glyphs, so it is shortened and the verb kept); the
  color lane carries its arm step.
  Instrument: the 42-label sketch pin, every guide at the body
  tier, the seam pin.
- **The laser pair is named `laser`** - the theme row's word, the
  retired spelling still loading the pair it always named.
  Instrument: the settings pins (the round trip, the old spelling's
  landing, the refusal naming the new word alone).
- **The PUBG chord read whole** - zenictra's wire is not where a
  held scope plus a swept aim plus a fire collides: two held keys
  are two independent fingers, byte-exact; the sweep rides
  Waydroid's POINTER pipe while the bubbles ride its TOUCH pipe -
  two devices inside Android, three live pointers, over the
  platform's measured ceiling of about two. Not the kernel, not the
  PC, not the wire; the platform's two-device reading, or the
  keyboard's rollover for a chord with no mouse in it.
  Instrument: the two-key interleaving pin and the seven-key
  shape (both run this night), Waydroid's own client source, the
  FAQ's one-minute test; no Android seat was available to measure
  the game's reading, and the record says so.
- **The window stands open from the boot** - the owner's ask that
  `zenictra on` start with the controls already there, no console
  click needed. One named const (`MenuState::BOOT`) carries the
  law; the console's click becomes the fold (the door toggles).
  The honest cost was MEASURED before the fleet ran: a standing
  window's living backdrop repaints a full-canvas frame every
  32 ms by design - ~1.7 ms a frame in release on a 1280x720
  seat (~5.4% of one core while it stands, against ~0.1% folded) -
  so the measurement lanes fold the window on the console's own
  click before their windows (their rows measure the ENGINE's
  floor and the bubbles' pixels, never the window's liveliness)
  and say so in their ledgers.
  Instrument: `the_window_stands_open_at_boot` (the named law) +
  the Proof lane's rows (pr_window and pr_edit: the panel's paint
  before any click, the fold's ink leaving, on real seats) + the
  measurement lanes' own fold notes.
- The night's record: audit-night-cybermaster-5.md.

### night-cybermaster-4 (2026-12-30) — the whole header is the grip, the event horizon's see-saw around a still ring, the demo stills signed

- **The header is one handle** - the drag-by-header law widened from
  the strip above the title to the whole header block, down to the
  viewport's top, so the title and the gap line drag too. No new
  surface: the same rect the paint and the hit-test already read.
  Instrument: the scene pin on the block's geometry (the title's
  rect and the ceiling bar inside it, no cell inside it, the block
  pinned under the scroll) and the proof battery's window row, which
  now drags by the title on a real seat and reads the second park
  back from the save banner and the config (the fleet's Proof lane:
  164,757 px moved, parked at (284, 95)).
- **The event horizon seesaws, and the ring does not** - rendered
  locally, the glow's rotated lean read as no motion (a radial halo
  asymmetrical by 35 percent), so the horizon gained a line with an
  axis; the choreography is the cosmostrix reference's scheduler
  carried whole, and the freeze is the rim lane's own gate (a frozen
  drag stops the clock and copies the cached stage). Instrument: the
  scheduler's six pins, the law's pins against two independent
  replicas (the pre-see-saw ring and glow, the line) at rest and at
  60 degrees, the hole and the ring's inner ramp identical at every
  attitude, the paint byte-identical per attitude; the cost measured
  in release (a sweep rebuilds the stage per ambient tick, 3.7 ms on
  the shipped stage against a 16 us copy on a hold).
- **A resize confirms, freezes and covers like a move** - the
  height-only resize joins adaptive-oQs-v7's two clocks (the 200 ms
  confirm, the 200 ms release lag) and adds the owner's curtain: a
  freeze engaged under a resize paints the panel's own black alone,
  so the laggy reflow of the rows under a changing height is never
  shown and every paced frame of the resize costs a box, not the
  backdrop stage's rebuild. No new surface: the same confirm clock,
  the same tick, one pure verdict (`cover_step`) beside the freeze's.
  Instrument: the verdict's truth table and a resize's whole life
  under the two clocks against a move's (which never covers), the
  covered-panel paint pin, and the proof battery's resize row on a
  real seat.
- **The signed set follows the assets** - the owner's two demo
  stills entered the three-lane digest ritual whole, the registry's
  table pinning their bytes. Instrument: `b3sum -c`, `sha512sum -c`
  and the SHAKE256 check read back clean on five rows each.

### night-cybermaster-3 (2026-12-30) — oQs Guard, the stable pin at 1.101.0 read from one file, the release page left to GitHub

- **The stable pin is single-sourced** - the owner's upgrade to
  Rust 1.101.0 exposed that thirteen workflow steps and three musl
  target-add lines carried the version as a literal; every lane now
  reads it through `scripts/ci/stable-pin.sh` (the file that owns
  the pin; no channel named is a red), so a bump is the two-file
  change the pairing law names. Instrument: the lanes' exact command
  shape run against the new pin (the script printed 1.101.0; rustup
  installed that toolchain and its musl std), and the fleet's window
  on the new bytes - all thirteen lanes green.
- **The verifier moves in lockstep with the MSRV, and the reason is
  written beside its pin** - Kani compiles the crate with the rustc
  its bundle carries and cargo refuses a crate whose rust-version is
  newer: 0.68.0 carried a 1.100 nightly, below 1.101.0; the pin is
  0.69.0 (the first 1.102 beta). Instrument: the Kani lane green on
  the new pair (36 proof harnesses, no contracts touched by the
  verifier's breaking changes).
- **The tree follows the pinned formatter, proven token-identical**
  - rustfmt 1.101.0 lays a documented macro invocation's arguments
  one per line; sixteen harness macros in the Kani proofs moved.
  Instrument: the digest of the file with every space, tab and
  newline removed is identical before and after; every harness name
  the lane pins still resolves; 478 lines under the 600 cap; 517
  passed, 0 failed, 9 ignored with zero warnings (warnings denied at
  the manifest).
- **oQs Guard is the CI fleet's name** - the live tree renamed (45
  replacements, 27 files), the dated records kept. Instrument: the
  rulesets read before the rename (one required check, a job name
  that does not move; the release gate matches by workflow path);
  yamllint, actionlint and codespell clean; the fleet's lanes green
  under their new names.
- **The release page is GitHub's own default** - no authored title
  or body; GitHub's generated notes. Instrument: the pinned action's
  source read at its SHA (the name defaults to the tag; the notes
  are composed from GitHub's generate-notes endpoint), the endpoint
  previewed read-only for this repository's tag, and the published
  page set to that shape and read back (five assets, prerelease and
  immutable flags unchanged).

### night-cybermaster-2 (2026-12-30) — the control surface named oQs-control, the write row calibrated from its population, the trailer gate

- **oQs-control is the control surface's one name** — the owner's
  word: rename the set-master control, all of it. Live-tree-only
  by the estate's history law (119 replacements over 53 files; the
  window's title, the daemon's spoken strings and their proof
  selectors in lockstep, the comments, the pins, the live docs;
  the GLOSSARY entry names the date and the lineage). Instrument:
  the suite read 517 passed, 0 failed before and after on the
  pinned toolchain; the title's width pin follows the measured
  arithmetic (360 px at 20 characters).
- **The write row's band is the logged population's** — the
  flake's cause measured, not argued: 60 calm-witness readings
  logged in the latency ledger span 18..66 us and 51 of them fell
  outside the day-one band of their line; the lane was red on one
  to three seats of every push for a day on byte-identical code.
  The calibration (pin 44, band 35: three sigma, pooled; the
  ledger's own retune lane, the owner's approval) keeps the row the
  gross-regression sentinel and states its cost; a dynamic center
  on the instrument's reading was evaluated and refused with its
  numbers (r = 0.81, residuals -11..+20 us). The arbiter is
  untouched. Instrument: the seat-load dry-run's population replay
  - every logged reading through the real table and the real
  arbiter, the gross regressions red, the day-one bands' refusal of
  51 of 60 read back as the cause - 95 controls green.
- **The commit-msg trailer gate** — a tool vendor's attribution
  trailer never rides a commit: git's own trailer parser over the
  message, an anchored denylist of vendor identities, one match
  refusing the commit with the line named; prose naming the vendor
  passes, a human co-author passes. Instrument: a ten-case fixture
  matrix on gate-keepers section 0 and the end-to-end pair (a
  planted vendor line refused with HEAD unchanged, the owner's
  shape landing byte-for-byte). The law row: RULES.md.
- **The storm dry-run repaired** — it had crashed on the drain
  floor's window since night-cybergym-3; the window is now a
  proven control (a banner ahead of the injection is not the
  drain; the control that can fail reads 19 against 16).
  Instrument: DRY-RUN: PASS, every healthy case pinned, every
  control red.
- **The witness tax judge's lower edge retired** - the written
  law ("a NEGATIVE reading ... never a red") was published beside a
  judge that still bit negatives with the band's floor and read
  noise red five times in two days; the dry-run's control had
  judged -2 inside a band of -10..10 and never met the edge. The
  judge now passes a negative with the noise-floor finding in its
  row; the upper edge and the forcing row are whole. Instrument:
  the witness dry-run replays the fleet's own shapes (-7, -12 on
  7.0; -3 on 6.8 - all green with the finding; 7 and 11 past the
  upper edge - red; the planted +40 red; the unpinned line red).

### night-cybermaster-1 (2026-12-30) — the one name re-branded, the estate's bots one identity

- **oQs-ZADC (Zenlysium Adaptive Dynamic Curiosity) is the one
  name** — the owner's word: "gather every architecture/engine
  name into this one, consistent and simple, matching my branding." The rename
  is live-tree-only by law (the estate's own d7ed309 precedent:
  the dated records keep their spelling, history is not renamed),
  and migration-safe by construction: the settings seal hashes the
  file's own bytes above the seal line — `read_settings_file`
  carries no template check — so a standing sealed config keeps
  loading byte-compatible and the new header text lands only on
  the next save; the `[zxq]` grammar stays frozen by the seal's
  byte-compatibility law. The label and its test pin changed in one
  commit (lockstep), 141+4 replacements across 56 live files.
- **oQs-BW1 (oxyzenQ-systems Bot Work 1) is the estate's bot** —
  the sweep read the whole tree first: AXP1 lives only inside a
  dated zylaxion audit's prose (the mirror machinery that stayed
  unported), gitbot appears nowhere, and the ONE live bot identity
  was the maintenance lane's zenictra-deps-bot — now oQs-BW1, in
  its commit identity and its Signed-off-by, with the landed deps
  commit keeping its historical author (history is not renamed).
- **The correction the record owed**: night-cafe-9's eleventh
  window was misread in a closing report (only the first FAIL
  annotation read, the write called green); the correction lands
  in the record itself, with the law named — read the annotations
  to the last row before a window is called. The honest estate
  corrects its own record, it does not edit it away.

### night-cafe-9 (2026-12-29) — the drag confirms itself before it spends, the storm violet whole, the boot hand-over self-heals, the trailer probe

- **adaptive-oQs-v7 (the owner's method, the owner's numbers): the
  set-master's drag freezes its own weight.** The rim's 31 ambient
  scene renders a second ran beside the drag's paced move paints —
  the overlap the owner read as heavy. A grip hold crosses 200 ms
  and the window self-freezes (the rim's clock stops, the beats
  stop); the move rides the paced paints alone; the release holds
  the freeze 200 ms before life; a hold inside the confirm window
  never froze anything. The machine is pure (`freeze_step`), pinned
  by five freeze pins, and the A/B measured: 532.7 ms of render
  handed back per 10 seconds of dragging — 33% of the drag's whole
  render budget.
- **codename-storm is the storm violet whole**: the W3C CSS
  darkviolet #9400D3 into its own hue at true dark #24122B, the
  first landing's gold start retired on the owner's word, dE 0.118
  against the brand measured before the byte moved.
- **The boot hand-over self-heals**: the unit's three holes (the
  trigger hung on a skipped ExecStartPost; the loop verified
  nothing; a spent shot never re-fired) retired by one shell — the
  attach's exit code rides through, the verify-and-land loop tests
  the REAL grant (each desktop-uid user opens the node read-write
  via setpriv + faccessat) and a not-yet-landed run re-fires until
  it holds (StartLimitIntervalSec=0, paced by the loop's own
  runtime). Proven against a mock sandbox; the grant never
  weakened.
- **The trailer probe**: the repo's hooks can reject, never
  rewrite; a scratch-repo commit and a throwaway-branch commit both
  produced the supplied text byte-for-byte, zero injected trailers
  — every commit of the night verified before its push.

### night-cafe-8 (2026-12-29) — the corners passed whole, two crests at 2.5x, the ambient lane never tears, the blackhole, the themes measured

The owner's sixth UI night on the set-master window: the rim's
corner cut audited and retired, two crests at 2.5x the pace, the
blink audited lane by lane, the still sky replaced by the
blackhole, the themes measured against their sources. The record is
[audit-night-cafe-8.md](audit-night-cafe-8.md).

1. **The corners are walked, and the perimeter is the rounded
   box's** — the owner's "a train entering an underground rail" read in the
   code: the night-cafe-7 walk visited the frame band (the outer two
   rows and columns) and never the corner squares; the arcs'
   diagonal pixels kept the resting shade while the crest passed. A
   Wayland limit was ruled out by construction - nothing between the
   painter and the buffer can cut a pixel the painter never wrote.
   The rim is now NAMED by the painter's own geometry (`on_rim`:
   inside the rim box's 16 px corner circle, outside the panel's
   14 px), its position the straight runs by length and the four
   corner arcs by their angle at the corner's center, and the walk
   visits every corner square. Instruments: the ring pin (every
   corner-square pixel against the two circles), the rendered pin at
   72 phases (the paint is the law on every rim pixel; every rim
   pixel lit by a passing crest; the blind diagonal pixel wearing the
   live color), the before/after renders (8 phases at the seam).
2. **Two long crests at 2.5x the pace** — 5.4 s a turn (the owner's
   word: still too slow, 2.5x; 13.5 s at night-cafe-7), the tick
   80 -> 32 ms so the per-step slide holds at ~13 px (an 80 ms tick
   would have jumped the peak ~32 px a step), the body a quarter of
   the rim each (1/8 each way: the constant lands what the record
   had claimed since night-cafe-7 - a twelfth each way had read as a
   sixth) and the second crest half a turn ahead (the owner's "there must
   be 2 rim animations"). The measured cost, stated: the window frame
   1.59 -> 1.76 ms on the audit seat (the rim's own walk 220 us - the
   corner squares and the atan2 positions), the dirty cells per tick
   686 -> 2110 and the ticks 2.5x, so the open window pays ~55 ms of
   render a second (5.5% of one core; 2% before) for the pace the
   owner asked for. Instruments: the constant-driven 360 pin on the
   plain grid (37 frames, corners included), the two-crest pure pins,
   the seam pins, the A/B bench.
3. **The ambient lane never tears a frame** — the blink audit ("the
   floating window blinks a few seconds, not often, at certain
   moments - the cache/diff update or a small bug?"). Read lane by
   lane: the "diff engine" the records named is NOT in this tree
   (the repaint damages the whole surface; whatever cell diff runs
   is the compositor's - the DEPENDENCIES row corrected); the stage
   cache is keyed and stable (one key, one build per resize/color/
   variant); the input region's resync commits nothing while the
   rects stand; the clocks walk the wall. The ONE lane that can show
   a torn frame is the slot policy's degraded reuse: four releases
   held by a slow or busy compositor (a loaded morning, a game's
   exclusive frame) and the cursor's BUSY slot is redrawn under its
   reader. The interactive frame keeps that last resort; the rim's
   tick now repaints through `repaint_ambient`, which skips its beat
   when every slot is held - a crest arrives a beat late, its clock
   walking the wall, never torn. Instruments: the pure `ambient_slot`
   pins beside the acquire policy. What stays the owner's: whether
   the blink still shows on the seat (a compositor-side diff would
   be outside this tree) - the next report tells.
4. **The blackhole is the backdrop** — the still sky rated 5/10 and
   the owner named the pick: "the center circle, the hole, black
   matching the default black background; the ring around it and
   the event horizon dynamic, following the theme - this one is
   rare." A pure function of the stage-local pixel's place: a black
   disk at the stage's center (20% of the short side), a ring hugging
   its edge (a raised cosine 1 px up from the hole and 4.5 px down,
   the live color's RING twin at full weight - 75% of the live color,
   the one backdrop field above the mid twin: a thin ring has no
   area to compete with the plates), and the event horizon's glow
   (a third of the ring at its outer edge, an e-fold every 30 px,
   exactly nothing five reaches out) leaning 35% toward its
   approaching side - the beaming the first M87 image made famous.
   The still sky and the settling dust stay one word away, pinned
   (their window-seat pin iterates both). Instruments: the pure-law
   pins (the hole black, the ring's peak at the horizon, the monotone
   glow, the lean's ratio, the e-fold, the bounds), the rendered stage
   exactly the law with a sentinel exclusion (the ring a thin closed
   loop, 422 pixels at 0.9+), the ink twin byte-exact, the pick, the
   window-seat count against the cells' rects, the rendered
   before/after under three colors.
5. **Three theme starts measured from their sources, four themes
   retired** - the owner's word: "aurora-borealis (the colors must
   match the real aurora borealis, 99% identical and measured from
   the source), codename-storm (golden x storm violet purple);
   laser-nanoseconds must be a real laser's red, 99% identical,
   measured; delete terminal-amber, atomic, cafe, depth-sea; and
   audit every existing theme against its source." A spectral line
   is a delta: its XYZ is the CIE 1931 2-degree observer's functions
   AT the wavelength; the sRGB gamut's edge is taken on the white ->
   line ray, so the HUE is whole by construction and the purity the
   gamut allows is the honest number. Measured (the CIE table at
   1 nm, fetched; its equal-energy sums checked at 106.86): the
   He-Ne 632.8 nm line -> #FF0048 (dominant wavelength 633 nm,
   0.2 off; excitation purity 68.8%); the aurora's OI 557.7 nm line
   -> #92FF00 (558 nm, 0.3 off; 75.8%), into the N2+ 427.8 nm
   fringe's hue at true dark (#20112D); CSS gold #FFD700 into CSS
   darkviolet #9400D3's hue at true dark (#24122B). The audit of
   the existing: oQs's start is Tailwind CSS v3's purple-500 byte
   for byte (fetched) - v4's oklch re-expression reads #AD46FF, 96.3%
   channel-identical; forest's is Material Design's Light Green 600
   byte for byte (m2.material.io); spaceship, z-cyber-blade, mariana
   and carbon are designs with no external source - stated as such,
   never as measured; every end at or under 16% HSL lightness, the
   white ink at 14.7:1 or better. Instruments: the settings pins
   (the measured bytes, the retired spellings loading as the default
   pair, the dark-end law over eleven distinct pairs, the theme row
   of eleven), the rendered sheet of all eleven at the owner's
   canvas. The night's second landing added the Tron: Legacy pair,
   measured from the film's own light: the ribbon body's pooled
   median #00AEDB (1,383,193 px under the stated selection law)
   into its own true dark #11272D, the white glow band's pooled
   median #F6F6F4 (7,684 px, brightness 0.94-0.985) into the grid's
   night #22221C - the closeness stated where it lands (dE 0.080
   against z-cyber-blade, 0.097 against carbon).

### night-cafe-7 (2026-12-29) — the still sky, the long crest, the ambient furniture

The owner's fifth UI night: the horizon's review, two candidates
offered and one named, the rim's second pace-up, the grey retired
from the frame. The record is
[audit-night-cafe-7.md](audit-night-cafe-7.md).

1. **The still sky is the backdrop** — a pure hash of each
   stage-local pixel's place: presence and magnitude independent
   draws, a luminosity law (the draw squared) over the live color's
   mid twin, one star per 1250 px, the void exactly zero, the stage
   black under the machinery (the live finding: a lit stage boxes
   every cell). The settling dust, the horizon and the two washes
   stay implemented and pinned, every pin VARIANT-EXPLICIT (the
   horizon's law on its own solo stage; the frame proven to wear
   the ACTIVE pick byte for byte). Instruments: the backdrop pins
   part four (the pure laws, the luminosity law, the sentinel-backed
   stage render, the window-seat count against the cells' rects),
   part three's frame pin, the pick pin.
2. **The label law's strength claim, fitted to both pick families** —
   a sparse field carries no line for a label to ride onto; the
   first cut's two-scroll probe would have passed vacuous. The pin
   sweeps a fixed twelve-scroll ladder and asserts the lit probes;
   the horizon's ridge claim rides with it whenever that pick
   returns. Instrument: the part-three pin.
3. **The rim's long crest at twice the pace** — 13.5 s a turn, a
   quarter of the rim lit, on the owner's word; the dirty count per
   tick doubles and the ticks per turn halve (a turn costs the same,
   the light walks twice as fast). Instrument: the constant-driven
   360 pin + the crest-shape pin.
4. **The furniture law** — every separator, the two boundary bars,
   the thumb and the handle in the live color's dark twin, the
   rim's own resting ink; night-cybergym-3's permanent grey retired
   from the product whole. Instrument: the furniture pin in paint
   part six (byte-exact under three colors, the retired grey
   counted to zero).

### night-cafe-6 (2026-12-29) — one glowing line, the rim at twice the pace, the ceiling bar

The owner's fourth UI night, the night-cafe-5 work verified on
rendered bytes first. The record is
[audit-night-cafe-6.md](audit-night-cafe-6.md).

1. **The long-horizon stars is ONE line** — the exact-center law
   (`sh / 2`), the flat-topped core over a Gaussian halo, the live
   color's mid twin. Instruments: the pure center/bow, core/halo and
   ink pins, the ridge-alone render pin, the window-worn pin.
   (No longer the pick since night-cafe-7; the pins went
   variant-explicit so the flip back stays proven.)
2. **The label law as a law** — a label's rect is never an
   exclusion, proven against a backdrop-only render at two scrolls.
   Instrument: the part-three pin.
3. **The ceiling bar** — the header's rule is the viewport's
   ceiling bar, the floor bar's exact mirror, one pure law
   (`window_rule_bars`). Instruments: the rule pins in
   scene_tests_6 + the rendered header-band pin.
4. **The rim at twice the pace** — 27 s a turn on the owner's
   word, the compact crest carrying the faster walk. Instrument: the
   constant-driven 360 pin.

### night-cafe-5 (2026-12-29) — the two-sided kernel contract, the crest that plays, the silent states

The owner's third UI night plus the kernel contract. The record is
[audit-night-cafe-5.md](audit-night-cafe-5.md).

1. **The kernel contract, both sides** — below 6.6 a cold refusal,
   beyond 7.4 an honest no-promise warning. Instruments: the pure
   ceiling pins + the LIVE reject on this seat's own 5.10 + the
   doctor/status/setup render pins.
2. **The crest that plays** — the half-turn wash that read static
   became a compact traveling light; the 360 proven on rendered
   bytes (26 frames, monotone, one seam crossing). Instrument: the
   end-to-end pin.
3. **The adaptive label law** — tier, then tail; the frame never
   moves. Instruments: the pure pins + the worst-case estate pin.
4. **The long-horizon stars** — the owner's named backdrop, the
   oklab floor's perceptual tuning found live by the probe.
   Instruments: the bow/family/ridge pins + the pick pin. (The
   family reshaped to ONE line the next night — night-cafe-6 below;
   the line left the pick at night-cafe-7 for the still sky, its pins
   variant-explicit.)
5. **The silent states (Option B)** — the underline, the ring
   twin, the hover, the cinema tokens. Instruments: byte-exact
   pins for every half.

### night-cafe-4 (2026-12-29) — the centered frame, the wall-clock cure, the ledger audited

The owner's second UI night. The moves land one entry each below
as they close; the record is
[audit-night-cafe-4.md](audit-night-cafe-4.md).

1. **The frame's chrome centers dynamically** — the header's
   title and the footer's four rows on the panel's true midline
   (panel_w, not the odd content floor), the body keeping the
   left-to-right law. Instrument: the two-law placement pin
   (`the_body_flows_left`, part eleven's own seat) — green, and
   the first draft's half-pixel drift was caught by the pin
   before CI.
2. **The micro-blink cured at its root** — the per-pass
   accumulator clocks (the rim, the press motion) raced at
   pointer-event speed; both now walk MEASURED wall time with
   cadence-gated repaints. Instruments: the pure phase pins
   byte-identical through the change + the wall-clock wiring (the
   live-seat shape every Instant clock rides; the crest's smooth
   13.5 s walk through a drag is the owner's own next proof).
3. **The setup ledger audited live** — built and run, three
   stale finds fixed (the canonical trigger spelling, the units'
   blake3 the README always promised, the redundant start).
   Instruments: the setup family's 7 pins + the live output read
   against the canonical bytes.
4. **The dependency ledger as a document** — the measured graph
   (10 direct, 57 unique), the no-toolkit answer with every
   craft's own file named, the bans, the priced costs.
   Instrument: the doc's own re-verify commands (cargo tree,
   the lock grep, the dep-bans gate) — every number re-runnable.

### night-cafe-3 (2026-12-29) — the set-master's own name, the shapes follow the style, the goodbye word

The owner's five asks, one entry each, each closed the night it
was asked. The record is
[audit-night-cafe-3.md](audit-night-cafe-3.md).

1. **The header renames.** The floating window's title is
   "zenictra set-master control" — the panel names what it is; the
   CLI banner keeps the old tagline (its own surface). One line in
   the sheet, the living comments and the pins following.
   Instrument: the banner pins (the surface's title row, the
   krypton title face, the font lane's glyph coverage) — all
   re-run green the same hour.

2. **The rim crest slows 3x.** Twelve seconds a turn read fast to
   the owner's eye; the turn is thirty-six now, the pure laws and
   the 80 ms tick untouched (the phase advances a third as far per
   tick), the four living docs that name the turn following.
   Instrument: the rim pins (unchanged — the laws are the same;
   the period is a constant) — green.

3. **Every button follows the style, realtime.** The cells'
   silhouette was one hardcoded chamfered octagon; now the seven
   shapes the style row names ride the wide frame as true-pixel
   SDFs — every cut inside the word's 8 px margins (no ink
   clipped), the one-pixel machined bevel on every shape, the
   oQs pair the default (the estate's own signature), the orion
   a concave-scooped plate (the star's waist curves — the full
   star cannot hold a full-width word and the curve is the
   honest wide-button reading, a decision the record names).
   Instruments: the dynamic-silhouette pin (seven distinct plate
   counts on the same cell, the identity probes, the next-frame
   re-cut) + the re-cut crystal pin (byte-exact, the integer
   legs) + the default pin — all green.

4. **The turn-off plays the goodbye.** The oQs opening cinematic
   shows twice now, start to turn-off: the turn-off ROW (the GUI
   button, the ask's own words) arms a farewell that paints the
   word alone over an inert, empty-region canvas and closes the
   scene at the word's plain 2.2 s bound. The first cut also
   deferred the CLI `off` verdict through the word — and the
   supermassive lanes caught the takeover player missing its
   10 s exit on three of six seats (green at 2.28 s on the 6.8
   seat: the goodbye live, the exit contract broken); the
   deferral is reverted the same hour and the CLI keeps its
   synchronous exit, the root-cause hunt named as the follow-up.
   Instruments: the farewell pins (the inert region law over
   every mode shape, the word-alone paint, exactly nothing at
   the bound) — green; the wall-clock completion lane (the tick)
   is the same untestable shape the startup openings ride, proven
   live on the 6.8 seat's 2.28 s gap, stated in the record.

5. **The left-to-right law, verified and pinned.** The audit
   found the placement pass already true (labels, titles, rules
   and rows anchored at the left content pad; ascending x;
   wrapped lines returning to the left pad) and the pin keeps it
   LTS-true. Instrument: the placement pin — green.

### night-cafe-2 (2026-12-28) — prepare close LTS, round two

The owner's close-LTS pass, second round. The moves land one entry
each below as they close.

1. **The uinput reboot bug, closed at its root.** The owner's
   transcript showed `on` refusing after every reboot with the rule
   installed and the login hand-over run. The binary in the
   transcript predates the night-caffeine-3 diagnosis (the generic
   line it printed is the pre-diagnosis text), and behind the
   diagnosis a real race stayed open: the hand-over fires the moment
   /run/user/<uid> appears, attach's heal lane reads "a live seat
   session" before the session is active, reads no seat, and stays
   quiet. The hand-over unit (`assets/zenictra-handover.service`)
   now re-triggers the uinput node after the attach - a
   twelve-second retry loop, the leading dash keeping a failed
   trigger non-fatal - so logind grants the active seat user the ACL
   the moment the session is active. No group, no mode change, no
   sudo after a reboot. Instruments: the diagnosis pins (seven, the
   remedies naming the hand-over) + the proof lane's udev half
   (`.github/workflows/proof.yml`: the rule installed on the
   runner's udev, the node pinned to carry the `uaccess` tag, the
   hand-over unit pinned to carry the trigger and to pass
   systemd-analyze). The logind half - the ACL landing for a live
   seat session - cannot be proven on a headless runner and is said
   so; the owner's next reboot is that proof.

2. **The drag made lightspeed** (the owner's report: the window
   felt heavy to move). Measured first, in release on the audit seat:
   the window frame cost 4.09 ms and the backdrop alone 4.60 ms of
   it — the oklab nebula's per-pixel weight walk — against 6 µs for
   the rim and 0.85 ms for the full-buffer diff; the drag path was
   already paced per frame and coalesced at the Frame event. The
   light field depends on the stage's size, the variant, the engine,
   the ink and the alpha alone, so it is rendered once per that key
   into a stage cache (`window_backdrop.rs` `backdrop_stage`) and
   every frame copies the lit spans out of it, the exclusions applied
   at the copy. The backdrop reads 0.135 ms after (34x) and the frame
   1.75 ms; the sheet's own ink is the remainder, named with its
   number as the next cost. Instruments: the thirteen byte-pins
   unchanged + the staging pin (two offsets, one light; the copy
   byte-identical; the canvas gate and the exclusions on the copy
   path) + the measured lane.

3. **The five audits and the hardening pass** (the owner's ask:
   audit whether, and why). The record is
   [audit-night-cafe-2-lts.md](audit-night-cafe-2-lts.md): CI warnings denied
   at the manifests; the refresh rate read off the compositor; the
   multitouch band at the domain's ceiling with the kernel's refusal
   halving it honestly (the "10" is the guest reader's, above the
   kernel); the design verdict with the font's small-size legibility
   as its named gap; the performance record with the remaining room
   named as the compositor's, the guest's and the keyboard's. The
   hardening pass found and fixed two real defects in the session
   layout codec — the parser held neither of the config lane's laws
   (`src/settings/mod.rs` `parse_layout`: at most fifty bubbles,
   every key once, pinned), and the separator was itself a domain key
   (a `;`-keyed bubble could never round-trip; the pipe separates
   now, legacy layouts still load, pinned). Instruments: the two
   layout pins + the rewritten 50x50 fixture with its premise stated.

4. **The oklab pipeline as the only color path** (the owner's law:
   "all colors through the oklab pipeline only - no other option").
   One module (`src/overlay/scene/oklab.rs`): `mix` for the
   per-bubble lanes (brightening, bevels, the dim ink, the backdrop's
   walk toward black) and a cached per-pair ramp for every gradient,
   read once per row - the per-pixel read cost the window frame
   1.72 to 2.44 ms and the row hoist returned it to 1.75 ms (release,
   the audit seat). The gamma engine that stood beside the oklab
   backdrop as a one-word flip is retired whole, with the backdrop's
   duplicate transform; the light's ink token (the channel-space
   deep twin, the approved #32194A) is the one named remainder, a
   definition and not a walk. Instruments: the arithmetic pin, the
   tenth seat's source pins (no channel-space blend in the lane, one
   transform in one module, the ramp cache's contract) and the
   backdrop's retirement pin.

5. **The oQs face's descender row** (the owner's "9 vs g
   indistinguishable - is that a limitation?"). It was the cell:
   the 5x7 domain had been pushed to its measured limit (pins
   holding the pair 8 px apart) and still read as one glyph. The
   tables carry eight rows - the classic seven plus a descender row
   - and g, j, p, q and y wear it: the g is an x-height bowl with
   its sweep below the baseline (23 px from the 9 on the direct
   alignment, never under 12 under a shift; 8 and 4 before). The
   line keeps seven rows, so every other glyph paints the bytes it
   painted; in a bubble a descender letter seats on its ink and
   steps its scale down only where the tail would clip (pinned
   whole on every shape at six sizes). The limit named: a 28 px
   bubble's letter is 15x21 px. Instruments: the rewritten pair
   pins, the no-clip pin, the seat pin, the preview lane, and the
   proof lane's key audit reading the table's own row count.

### night-cafe-1 (2026-12-28) — prepare close LTS: the example refreshed, the dynamic cursor

The owner's close-LTS pass, five moves: the dynamic cursor, the
ambient window light, the multitouch audit, the window border's
ambient life, and the shipped example refreshed.

1. **The dynamic cursor** (the owner's ask: the hand is for a control
   under the pointer, the plain arrow for the empty black). Inside
   the open set-master window the cursor was the pointing hand
   everywhere — the window's input region is the whole output (the
   modal consumes every press), so every Enter read as a hover under
   the night-cybergym-15 law. The shape now follows the pointer: the
   hand only over one of the window's own controls (the header grip,
   a visible cell, the resize strip — the same rects the press arm
   resolves), the arrow elsewhere. The verdict rides the pure
   `cursor_is_finger` law and re-runs once per crossed pixel, never
   per motion event; a request reaches the compositor only on a
   change of shape, and a fresh Enter re-requests whatever the
   pointer landed on (a Leave may have reset the compositor's own
   cursor). One concern one file: `src/overlay/scene/cursor.rs`.
   Instrument: the pure-law pin (`test/overlay/scene_tests_9.rs`).
2. **The ambient window light** (the owner's ask: the window's
   gradient follows the picked theme or custom color, realtime, no
   overhead). The backdrop's ink — one hardcoded purple, the brand
   color's deep twin — is now the LIVE color at the backdrop's own
   30% luminance (`window_backdrop.rs` `ambient_ink`, pure: the law
   the shipped twin already carried, now applied to a theme's start
   or a custom color alike; the default pair reproduces the shipped
   ink byte-for-byte, so a fresh install paints what it always
   did). The oklab ramp is rebuilt once per color the owner picks and
   cached per ink, bounded to the eleven themes plus a custom color;
   a frame pays one short search and one reference count, never a
   rebuild. The window's body, header and footer keep the pure black
   the owner's earlier law carved, so the light never conflicts with
   the ink. Instruments: the eleven existing backdrop byte-pins
   (unchanged) + two pins (`test/overlay/backdrop_tests.rs`: the ink
   law over every theme — eleven distinct lights; the stage lit
   differently under two inks, the cache answering the same ramp for
   a color it has seen). The pins caught their author twice on the
   first draft (an arithmetic slip in an expected byte; the wrong
   channel as the purple-vs-steel tell).
3. **The multitouch audit** (the owner's ask: audit first, document
   the limits honestly). zenictra's wire is independent by
   construction — one slot per bubble, one complete MT-B frame per
   keydown and per keyup, the button edges from a mask of active
   slots, no path reading another slot's state — and now pinned over
   the owner's exact seven-key shape in any lift order (the movement
   four and the skill three held together: fourteen frames, each
   naming one slot, the button rising once and falling once) beside
   the live click battery's `a` + `w` row. The audit record
   ([audit-night-cafe-1.md](audit-night-cafe-1.md)) names where the
   Waydroid collision can live instead: the host keyboard's rollover,
   the game's one-pointer joystick law (the phone's own), and
   Waydroid's InputReader ceiling — the last not measured here and
   said so. Instruments: the two interleaved-session pins
   (`test/mtouch_tests.rs`).
4. **The window border's ambient life** (the owner's ask: the border
   is ambient like the background and it lives - its colors turning
   360 degrees from the front top-left corner back to it, slow).
   night-cybergym-3's law ("the border is always permanent, grey -
   a theme or a custom color has no effect") is retired by the
   owner's new word: the rim rests in the live color's own dark twin
   and one crest of the live color walks it clockwise from the
   front top-left corner, one turn every thirteen and a half seconds (night-cafe-3's 3x, night-cafe-4's 1.5x on top, night-cafe-6's and night-cafe-7's 2x pace-ups)
   (`src/overlay/scene/window_rim.rs`: the pure position law along
   the perimeter, a raised-cosine crest, the ink-to-color mix). The
   cost, stated: the crest advances on the player's slowest tick
   (80 ms) and nothing ticks while the window is closed; every tick
   repaints the window into the out-buffer and the diff engine
   uploads the rim's moved cells alone; the walk reads the rim's
   two-pixel band only. The inner separators kept their grey until
   night-cafe-7 retired it whole (the furniture law).
   Instruments: the pure-law pins + the paint pin (the rim differs
   between two phases, the motion on the band alone, the live color
   under the crest, the old grey gone) + the three old grey-rim pins
   rewritten with the retired law named (`test/overlay/
   scene_tests_2.rs`, `scene_tests_7.rs`, `scene_paint_tests_2.rs`).
5. **The shipped example refreshed** (the owner's report: the
   example had drifted from the latest file's shape). The full
   settings row set the product writes sits in the example as the
   product spells it — the `[zxq]` rows with every theme, style,
   engine, opening and motion word (`oqs-laser` included), the
   `[[colors]]`, `[[canvases]]` and `[[sessions]]` block shapes, the
   `hash-sha256` seal line — the legacy status of the `[global]`
   gradient lanes named, the touch bubble named for what it is (one
   MT-B frame per held key), and the owner's local-first law at the
   top: the file is sealed under its own digest, a copied file is
   never yours to import, set it up by hand. Instrument: the shipped
   example's own parse pin (`the_shipped_example_parses_with_its_arrow_pad`).

### night-frontier-Z17, move 3 (2026-12-29) — the trampoline's dispatch measured directly, the tax a measured identity

The owner approved the residual-closing menu's third row: the
closure battery (Z14, move 2) judged the tap's tax against a FLOOR
(the kernel's own run_time_ns per dispatch) and bounded everything
above it with a LABELED band of 40 µs — "the fentry trampoline's own
dispatch cost (the unmeasured residue of the run-time clock, which
brackets the program body alone) plus the loaded-day marginal
dispatch cost". Nobody had measured the dispatch. This move measures
it, and the license's first claim ("the passive tap") becomes a
measured identity per LTS line.

1. **The NULL program.** The fentry trampoline around an EMPTY body
   — `r0 = 0; exit`, two instructions in the kernel's own encoding —
   loaded on input_event's own BTF id through the mutate battery's
   raw lane (BPF_PROG_LOAD with the verifier's log, BPF_LINK_CREATE
   with the fentry shape) and attached BESIDE the tap. It costs the
   host's input path nothing but the trampoline's dispatch.

2. **The same ABBA estimator, around a different moving part.** The
   NULL beside the tap at phases 1 and 4, absent at 2 and 3, the tap
   attached throughout; the level contrast is the NULL's marginal
   cost per press pair (two input_event dispatches), on the day, on
   the seat, under the load the day carries. The walk ends with the
   NULL released (its link and program fds closed, no pin touched —
   the leave-nothing law), and the tap's own accounting is read
   BEFORE the NULL's presses ride it, so the closure window stays
   the walk's last attached phase exactly as before.

3. **The identity, per kernel line: tax = body + dispatch +
   residual.** The tax is the witness walk's own level contrast;
   the body is the kernel's run_time_ns, two dispatches per press
   pair (the closure's floor); the dispatch is the NULL contrast,
   measured on the day; the residual is what the two measured terms
   leave — PINNED per line from its first green reading inside a
   narrow band (±12 µs: the two instruments' own noise — the w_r
   medians quantize at 1 µs, each contrast's observed spread spans
   ±6). The loaded-day dispatch the 40 µs band once swallowed rides
   the DISPATCH term now, read on the day it happens. A line the
   table does not carry while others are pinned is red (the forcing
   law); a residual outside its band is red the push it moves; a
   NULL reading past its sanity ceiling (60 µs) names the window —
   an EMPTY trampoline cannot cost the host's path that much; and a
   NEGATIVE tax is the noise-floor lane the witness battery's own law
   keeps whole (Z9: the tap cannot make the host's path faster) — the
   residual inherits it, published as the finding, never a red (the
   identity row's first live red, head `5ef4ca6`, was its own: a tax
   of -7 µs read as a cost; corrected the push it moved, the band
   untouched for every non-negative tax). The
   first green run (2026-12-29, head `9ad1780`, every seat's row
   PASS) landed the pins: 6.6 -2.2, 6.8 +0.6, 6.12-rt +3.8, 7.4 -2.1,
   7.0 +4.5 (the archive head's leg; the shared host lane read -2.3
   beside it, both inside the band) — and every dispatch read -1..2
   µs, the stated physics read back.

4. **The first live load refused the NULL program's name** (the host
   lane, head `d37c7ca`): errno 22 before the verifier could speak —
   the kernel's own name law, BPF_OBJ_NAME_LEN (16) counting the
   terminator, refused a 16-character name. The name is 11 characters
   now and the dry-run pins the law (the floor certificate's rows in
   the same lane read all green after their two corrections).

5. **What the reading means at this resolution, stated.** A quiet
   seat's trampoline dispatch is tens of nanoseconds a call — two
   calls per press is a fraction of the estimator's microsecond —
   so the NULL contrast reads 0 ± the noise on a quiet day, and
   THAT is the measured claim: the fentry dispatch is below the
   instrument's resolution on a quiet seat, and a day that lifts it
   is read, not assumed.

Instruments: the module (`scripts/supermassive/sm_trampoline.py` —
the NULL words, the load and release through sm_mutate's raw lane,
the ABBA walk riding sm_witness's round measure and level contrast,
the identity, the residual pin table) wired inside the witness
battery's stats-armed window after the closure rows + the local
dry-run (`scripts/dev/dryrun-trampoline.py`, 34 controls: the landed
table's every line judged, the noise-floor lane, the words
against the kernel's encoding and the name against the kernel's own
length law, the walk's state sequence over a scripted seat with the
held program released on a red round, the identity's arithmetic, the
residual judge's whole table, the ceiling, the rows through the real
battery_rows). RULES (the
witness-tax row), CREDIBILITY (row 65) and the witness tax ledger
(the trampoline section, the residual table landed from
the first green run) carry it.

### night-frontier-Z16, move 2 (2026-12-29) — the per-verb syscall floor certificate

The owner approved the residual-closing menu's second row: the Z14
floor certificate (sm_economy) proves the touch lifecycle pays exactly
its protocol floor, K = 2 — and every OTHER lifecycle verb had only a
NAME allowlist (sm_allowlist, the closed set). A verb could spend a
hundred syscalls of legal names, or silently skip a step of its own
shape — a pin never planted, a map never created, the hand-over never
made — and every name would still be legal. This move names each
verb's FLOOR, and "a system that does not name a floor is red".

1. **The floor is DERIVED from the estate's own shape, never typed
   as a number.** The shape is read from the tap's own ELF (the
   tracked prebuilt object the loader embeds, the parity gate's own
   artifact): the `.maps`/`maps` section's OBJECT symbols are the maps
   (3, by name — control, dropped, events; a SECTION symbol is not
   counted), the program sections are the programs (1,
   fentry/input_event); the device the player creates is the one
   uinput touchscreen (a named constant with its source named); the
   pin plane those imply is every map, the program and the link (5).

2. **The floors, per verb, each the shape's own arithmetic**
   (`scripts/supermassive/sm_floor.py`): attach owes MAP_CREATE >= maps,
   PROG_LOAD >= progs, the link opened >= 1 (LINK_CREATE or
   RAW_TRACEPOINT_OPEN — the loader's own lane is the latter: a raw
   tracepoint open with a NULL name routes a tracing program to the
   trampoline link), OBJ_PIN >= maps + progs + 1,
   MAP_UPDATE_ELEM >= 1 (the gate's own initialization), mkdir >= 1
   (the pin directory), chown >= maps + progs + 2 (the directory and
   every pin handed to the desktop user — the root verb's whole
   reason), open >= 1 and write >= 1 (the transparency record); on
   owes OBJ_GET >= maps (every map pin opened), MAP_UPDATE_ELEM >= 1
   (the gate-on write), /dev/uinput opened and UI_DEV_CREATE called
   >= devices; off owes OBJ_GET >= 1, MAP_UPDATE_ELEM >= 1 (the gate
   closed) and kill >= 1 (the bell — the walk traces the off that
   STOPS the parked player); detach owes unlink >= maps +
   progs + 1 and rmdir >= 1 while the plane stands — an absent plane
   is the honest no-op, the row names it. A verb the table does not
   name is red by law (the certificate refuses to pass a verb it
   cannot account for); an object that does not read derives no
   floor and every verb is red.

3. **The spend is counted from the SAME trace the allowlist rides**
   (no new instrument): the bpf lane split by its command, the
   uinput ioctl in all three of strace's spellings, the open of
   /dev/uinput, the unlink/chown/mkdir/open families summed over
   their spellings. The floors are lower bounds by design: the names
   stay the allowlist's business and the count above the floor is the
   seat's — what the floor catches is a step of the estate's shape
   that never happened. One more row witnesses the plane itself
   after attach: the pin directory holds exactly the ELF's maps (by
   name), the program's pin and the link's.

4. **The first live reading judged the instrument, twice** (the host
   lane, head `178b2dd`). attach's link member read 0/1 while its
   five pins stood planted — the loader never calls BPF_LINK_CREATE:
   `bpf_syscall.rs` opens the tracing link through
   BPF_RAW_TRACEPOINT_OPEN with a NULL name (aya's FEntry idiom), and
   the floor had named the wrong spelling; the link is a FAMILY now,
   both spellings summed. off's bell read 0/1 — the allowlist walk
   stopped the parked player with an UNTRACED off (that one rang the
   bell) and then traced a SECOND off against an empty pid slot: every
   name legal, the bell never inside the window. The stop now rides
   under its own strace, so the traced off IS the bell. Both are the
   certificate doing its job on its own author.

5. **The due-diligence picture.** `attach` runs as root, and this is
   what that root verb spends: every name in the closed set, every
   count at or above its shape's floor, the plane holding what the
   ELF declares — the three maps created, the program loaded, the
   link created, five objects pinned, six ownerships handed over,
   the directory made, the record written — counted, not asserted.

Instruments: the shape and floor module (`sm_floor.py`) + the rows in
the allowlist battery's verb walk (`sm_allowlist.py`: one row per verb
after its closed-set row, the plane's row after attach) + the local
dry-run (`scripts/dev/dryrun-floor.py`, 33 controls: the real ELF to
the symbol, a synthetic object whose SECTION symbol must not count,
every floor's arithmetic, the judge's red shapes, the parser's
spellings, and the REAL allowlist walk over a scripted seat — the
strace stub writing each verb's canned trace, the pin plane a temp
directory the stub plants and removes, a pin never planted, a map
never created, the link never opened, a foreign pin on the plane, an
object that does not read). RULES (the closed-set row), CREDIBILITY
(row 64) carry it.

### night-frontier-Z17, move 4 (2026-12-29) — the confluence law completed: the whole dispatch, the boundary as a law

The owner approved the residual-closing menu's fourth row: the
Z15 diamond proved the three wires' books commute and NAMED its
scope — the play mode's replay arms, the modal window and the echo
filter were "outside the model". This move brings them in. It is
COMPLETENESS, not a new depth: "the whole dispatch is proven" means
the diamond's scope now covers every wire the overlay's button
dispatch answers, and the boundary Z15 listed as a scope is stated as
a LAW.

1. **The laws made pure in the product.** The two echo nets (the
   stamp net around the synthetic press, the pass-through flag net)
   rode two `if`s in the dispatch; they ride ONE pure verdict now,
   `echo_drop(pass_through, echo_window, is_left, is_down, stamp_ms)`
   — a LEFT Button(down) is dropped exactly when its stamp lies
   inside the echo window OR the flag stands; the RIGHT button and
   every release are never the echo's. The modal's consume law is
   pure too: `modal_consumes(menu_open, inside)`. The dispatch rides
   both (the behavior identical; the unit pins cover the corners).

2. **The model** (`src/ebpf/kani_dispatch_model.rs`): the books
   the dispatch writes — the adoption book, the key's held book,
   the edit lane's carry and selection, and the new six: the
   pass-through flag, the echo window, the modal's door, the mode,
   the pending toggle, the replay's armed flag — against ten event
   kinds on five wires (the pointer's left and right buttons, the
   adopted finger's down and up, the key's down and up, the drain's
   open and close, the mode flip), each kind with a NAMED read set
   and write set, and a step through the product's own pure laws in
   the dispatch's own order: the touch lane's rule, the echo nets,
   the modal's block (every button event disarms a live gesture;
   only a PRESS inside the rects fires a cell — the cell's writes
   over-approximated to any value, every real cell action a subset;
   a release inside is swallowed with no book moved), then the arms
   by the mode (the edit lane's Select/Attach/Drop and the release's
   settle; the play arms — the console's door toggles, a press
   elsewhere opens a recording, a release closes it).

3. **The laws proven** (`src/ebpf/kani_dispatch.rs`, ten harnesses
   on their own leg in `kani.yml`):
   - the whole-space laws of the new arms — the echo nets drop
     exactly the LEFT down inside them (the wrap included); the echo
     window brackets its own press, its edges included, one past
     either edge outside; a release that follows its press (a held
     gesture under the 49.7-day u32 wrap — the order the drain
     itself rides) lands inside the closed window; the hand-off
     hands a recorded gesture whole and in order only when its
     release closes it, nothing while open (every length its own
     branch, every coordinate and shape symbolic); the open window
     consumes exactly the press inside its rects;
   - the faithfulness of the sets — the reach of every event reads
     ONLY its named books (two states equal on them answer the same
     verdict), and no step moves a book outside its named writes;
   - **the diamond, completed** — for every state and every pair of
     events of DIFFERENT wires whose write sets are disjoint and
     that read no book the other writes, both orders leave every
     book identical and each reach verdict equal. Z15's three wires
     are the special case;
   - **the boundary, as a law** — the exact complement: two events
     that both write one book, or one of which reads what the other
     writes, do NOT commute, and the loop judges them in the order
     it receives. Three concrete cells pin the three classes: the
     echo boundary (the same left press is the player's before the
     drain opens the window and an echo after), the modal boundary
     (the same press fires a cell while the window stands and
     reaches the lane after the player's flip closed it), the mode
     boundary (in the edit mode the press is the lane's, in the play
     mode the same press opens a recording) — each cell pins a
     divergence in reach AND in the books, never denied.

4. **What the verifier caught, on its own model.** The first cut of
   the model let a RELEASE inside the open window fire the cell's
   writes. Two harnesses failed at once — the write-set law (a
   release moved books outside its named writes) and the completed
   diamond (a RIGHT press and a swallowed finger-up both wrote the
   pending toggle in one order only) — and the product's own guard
   named the fix ("only PRESSES resolve the menu"). A second cut
   asserted the echo window's closing edge against an arbitrary
   release stamp, and the release-before-the-press cell refused it:
   the premise is the drain's own order, stated now. The hand-off
   harness rode a symbolic Vec length for six minutes (the heap
   model splits on a symbolic capacity); restated per concrete
   length with symbolic contents it proves in four seconds. Ten
   harnesses, 10.7 s of verification summed, the leg's cap 12
   minutes.

Scope, stated: the model's transitions are the product's pure laws
(`touch_lane`, `echo_drop`, `modal_consumes`, `echo_window_opens`
and `_closes`, `press_verdict`, `deferred_handoff`); the modal's
cell actions write the books through an over-approximation (a
consumed press may write the lane's books, the door and the pending
toggle to any value — the kbd form, the window's own carries, the
settings and the scroll are not books here); the play arms' reach is
the dispatch's (a press on the console, a press elsewhere, a
release). The Wayland binding, the repaint and the config writes
stay outside every Kani model, as they always have.

Instruments: the product laws (`src/overlay/scene/cinema.rs`
`echo_drop`, `modal_consumes`; the dispatch riding them in
`pointer_button.rs`) + the unit pins (`cargo test`, the echo corners)
+ the Kani family (`src/ebpf/kani_dispatch.rs` with its model
`kani_dispatch_model.rs`, ten harnesses on the leg
`whole-dispatch-law` in `kani.yml` — every family its own runner and
cap). RULES (the touch row), CREDIBILITY (row 63) carry the law.

### night-frontier-Z16, move 1 (2026-12-29) — the seat-load witness and the non-widening arbiter

The owner approved the residual-closing menu's first row: the
fleet's reds were judged by a human clicking re-run — a click,
not a law. The Z11 ledger already recorded a swing a single re-run
could not clear, and the night before this move the 6.8 e2e seat
read the write median red on three attempts of one head while the
host lane read 176 us once; four clicks bought a green. The law,
in two halves (the record: the night's audit at
audit-night-frontier-Z16.md):

1. **The witness reads the seat, never the code under test.**
   Around the straced ladder the battery samples the kernel's own
   PSI (`/proc/pressure/cpu`), the guest's own steal accounting
   (`/proc/stat`'s steal column), and the scheduler's accounting for
   the measured pair — the tracee and its tracer, their runqueue
   wait against their run time. The kernel writes them; the battery
   only reads. A source that does not read is named absent, never a
   zero pretending to be a reading.
2. **The arbiter, non-widening.** A red median with a calm witness
   is the regression shape and stays red — never re-sampled (a
   re-sample could wash a real drift out by luck). A red with an
   elevated witness is a seat-load finding, published as such and
   never silently green: the battery re-samples inside its own
   window, bounded (two re-samples at most), each gated by the
   witness — only a calm re-sample's median judges, in band (the
   row passes WITH the finding, the first reading and the witness
   numbers in the row) or out of band (the red stands as the
   regression shape). A seat that never calms inside the bound
   leaves the row red with its trail named: the human re-run stays
   the arbiter for THAT seat. No witness, no re-sample.

The thresholds are a first cut from the physics (steal above 2% of
the seat's CPU budget, the pair's wait share above a half, PSI some
avg10 at or above 1% or its window share above 1%), published with
every window as the provenance lane the pins themselves ride; they
retune from logged readings, never widen by a red.

The first live reading named the fourth source — the INSTRUMENT's
own. The first head to carry the witness read green on five seats
(write 18..30 us) and red on the 6.6 e2e seat (63 us, max 281,
against the 28 pin) while that seat's three kernel books read
INSIDE the green seats' own range (steal 0.03%, wait share 0.00,
PSI some avg10 0.38%) and the product bytes were every green seat's
own. The arbiter judged as its law said and was honest and wrong
about the cause: a strace-mediated duration is the tracee's syscall
plus two scheduler handoffs, and the host's sub-millisecond
scheduling latency between them sits below the guest's steal
accounting, below PSI and below the measured pair's own schedstat
(the guest's runqueue saw them run: 484 us waited against 177,839
us run — while the host kept scheduling them slowly). The reading
that DID see it was already in the log as provenance, never judged:
the tracer's own perturbation of the press — the straced press
median against the same run's untraced one — 750 us on the red seat
against 219..488 us on every green seat of two runs. The witness
carries it as its fourth source now, joined to the kernel books
before the witness speaks: the quantity a straced row actually
rides (the tracer's ping-pong is the floor of every `-T` duration),
independent of the code under test to first order (the same run,
traced against untraced, the product's own propagation cancels at
the medians; a code that adds syscalls per press moves the
allowlist's pin). Threshold a first cut, 600 us, the readings on
either side; the same law rides it — a red under calm books and an
elevated instrument is a seat-load finding, re-sampled under the
calm gate, published, never silent; a seat whose instrument never
calms leaves the red standing with its trail. The band did not move
(the 6.6 write pin stays 28, 16..40): a finding is not a re-pin.

Instruments: the witness and the arbitration (`sm_seatload.py`) + the
straced window riding them (`sm_latency.py`) + the local dry-run's
controls (`scripts/dev/dryrun-seatload.py`, 72 checks — the parsers
over synthetic proc files, the load arithmetic to the digit, every
witness state, the arbiter's whole decision table, the band's edges
to the microsecond, the battery's OWN loop over a scripted seat —
one window on a calm seat, exactly three at the bound, the gate
shut on every loaded re-sample — and the instrument's own shape: the
6.6 reading judged, the green range calm, the threshold's edge, the
instrument-only readable window, the loop's 6.6 shape on both
outcomes). The dry-run's first run caught the steal column counted
twice — the aggregate and the per-cpu rows summed together — before
any seat saw it.

### night-frontier-Z15, move 2 (2026-12-28) — the confluence law: three wires, the books commute, the lane serializes

The "one verdict, two surfaces" law (the mouse and the adopted
finger drive ONE button lane) was pinned by unit samples of the
pure `touch_adopt` rule. This move asks the question a serialized
event loop leaves open — can the ORDER in which the three wires'
events (pointer, touch, keyboard) interleave change the player's
state beyond the order the shared lane itself judges? — and answers
it whole-space, in two named halves:

1. **The rule made pure in the product.** The touch wire's lane rule
   is one function now, `touch_lane(book, id, down)` — the adoption
   book after the event AND whether the event reaches the shared
   button lane, in one answer — and the dispatch rides it (the
   behavior identical; the unit pins cover its corners). The Kani
   lane therefore quantifies over the product's own law, never over
   a copy of it.
2. **The reach law, whole id space** (`kani_wire.rs`): every
   adoption book (`Option<i32>`) against every finger id (`i32`) —
   a Down reaches the lane exactly as the adopted finger after the
   adoption (the first finger, or the adopted finger's own re-down);
   a second finger neither steals nor reaches; an Up reaches exactly
   as the adopted finger before the lift and frees the book; any
   other lift leaves the book whole.
3. **The local diamond (the Church-Rosser step).** A model of the
   three wires' books — the adoption book (the touch wire), the key
   book (the keyboard, the Z1 books abstraction), the edit lane's
   carry and selection (whatever reaches the shared lane, through the
   product's own `press_verdict`) — whose transitions are the
   product's pure laws. For ANY state and ANY two events of
   DIFFERENT wires that do not both reach the lane, the two orders
   leave every book identical, and each event's reach verdict is the
   same in both orders (a reach verdict reads the adoption book,
   which only the touch wire writes). No wire's event hides in
   another wire's book: the interleaving cannot breed a divergence
   the lane never saw.
4. **The named boundary.** Two events that BOTH reach the shared lane
   — the pointer's press and the adopted finger's press — serialize
   by design: a concrete cell pins that two presses on different
   bubbles select different bubbles in the two orders. That is the
   one-verdict law itself (the surfaces share one lane), and a
   confluence claim over the lane would be theater. A finite sweep
   of the same model before the proof measured the boundary's
   weight: 108,288 cross-wire pairs commute, 16,128 lane-meeting
   pairs serialize, and 7,568 of those genuinely diverge — the
   boundary is real, never vacuous.

Scope, stated: the model's transitions are the product's pure laws;
the arms' effects on the books (a Select moves the selection, an
Attach stands the carry, a Drop parks it, a release settles it) are
the documented law of the edit lane's bubble arms, read off the
dispatch. The play mode's replay arms, the modal windows, and the
echo filter were Wayland-bound imperative code outside the model
when this landed, and nothing here claimed them — night-frontier-Z17
(move 4, above) brought them in: their verdicts made pure in the
product, the diamond completed over every wire, the boundary stated
as a law. The reach laws are whole-space; the diamond is whole-state
over every event-kind pair with the bubble identity bounded to four
letters (the verdict reads identity and nothing else).

Instruments: the product rule (`src/overlay/scene/cinema.rs`
`touch_lane`, the dispatch riding it) + the unit pin
(`test/overlay/scene_tests_9.rs` — the rule's corners) + the Kani
family (`src/ebpf/kani_wire.rs`, four harnesses on their own leg in
`kani.yml` — the two reach laws, the diamond, the serialization cell)
+ this ledger's statement of the boundary.

### night-frontier-Z15, move 1 (2026-12-28) — the family law: the verifier's rewrite family, made a predictive invariant

Z13's first seal harvest made an observation: the tag follows the
VERIFIER FAMILY, not the build — three 6.x LTS lines answering one
digest, two 7.x lines (two builds on the 7.0 line) answering
another. An observation records; a law predicts. This move makes
the observation a predictive invariant the battery judges on every
full leg, every push, and a kernel line the table has never met can
refute before its pin exists:

1. **The families are the table's own compression.** The battery
   derives them from the seal table at load (`sm_drift.py`
   `_derive_families`): the lines grouped by the digest they
   answered, each family's span the lowest-to-highest line it was
   measured on. No second table to keep in step and no boundary
   typed by hand; the dry-run pins the derivation against the live
   table it is derived from.
2. **The prediction, from the families alone.** Four scopes, each
   named in the row: CONFIRMED inside a family's span (the measured
   lines); the BOUNDARY WINDOW between two families (today 6.13 ..
   6.99), honestly two-valued because the switch happened somewhere
   in it and the table cannot say where; PREDICTED after the last
   family's last line (today 7.5 and later, on any later major) —
   the law's forward reach, the shape the next LTS tests on its
   first run; and UNOBSERVED before the first measured family, where
   the law refuses to guess backwards (red: the family forcing row).
3. **The refutation.** A line answering a digest outside its
   predicted set is red with the digest and the set both named (a
   7.x line answering the 6.x family's digest, a third digest inside
   the window, a malformed tag), and the pin must not be baked until
   the families are re-derived from the reading. The window narrows
   itself from the bake: a 6.13 pin on either family moves or closes
   it, a third digest becomes a family of its own — the dry-run
   plants all three bakes and pins each resulting window.

Scope, stated: CONFIRMED on the five measured lines, PREDICTED
beyond them, silent before 6.6. The claim is narrow and testable —
the admitted image's tag is a property of the verifier's rewrite
family and of nothing else on a line; the build, the distro, and the
RT scheduler do not move it (the RT build answered the plain line's
digest; the Azure and the generic 7.0 builds answered one digest).
The cost table carries the same family shape and stays its own
instrument — a counted reading with a band, never a law.

Instruments: the family row in the seal battery
(`scripts/supermassive/sm_drift.py` `_family_row`, riding every full
leg and the runner) + the local dry-run's controls
(`scripts/dev/dryrun-admission.py` — thirty-eight family controls,
every refutation shape caught; one caught its own author's wrong
expectation — the first draft read a 6.14 line as PREDICTED after a
6.13 bake on the 7.x family, and the law answered CONFIRMED, the
family's span having become contiguous) + the living ledger
([VERIFIER_DRIFT_LEDGER.md](VERIFIER_DRIFT_LEDGER.md)'s family law
section).

### night-frontier-Z14, move 1 (2026-12-28) — the syscall floor: the economy proven minimal, not merely counted

The owner approved the deepening menu's certificate lane: the
counted quantities become the provable minima. The economy row
counted K = 2 syscalls per touch lifecycle since the tap mode's
sleep died (night-cybergym-3) — but a count is not a floor, and
"minimal" was a word, not a proof. Two halves landed, one
battery:

1. **The protocol floor, witnessed live.** The sync-report law
   the whole evdev wire rides, named from the kernel's own
   behavior: the probe creates its OWN device (KEY_F13 — a code
   outside the 50-key domain, so the estate's tap never records
   the probe's traffic whatever state the plane holds), writes
   ONE key event with no closing SYN_REPORT, and watches the
   device's own /dev/input node stay silent for a bounded 300 ms
   window — the input core's batching holds the frame back; then
   one SYN_REPORT lands and the whole batch arrives in a single
   read, key first. A delivery inside the silence window is the
   premise itself breaking, red with the kernel named.
2. **The arithmetic floor, derived.** A touch lifecycle is a
   down state committed at the keydown's own real instant and a
   lift state committed at the keyup's own real instant: two
   whole SYN-terminated writes (batching them into one write
   would delay the touch's onset past the realtime hold's law),
   zero sleeps between them (the hold is the OWNER's own key
   hold, never the player's schedule). Floor = 2 writes + 0
   sleeps — and the certificate row is the conjunction: the
   measured economy equals the derived floor exactly, any drift
   above it red the push it lands.

The instrument can fail in both directions: the probe (a partial
frame that delivers), and the certificate (a syscall the floor
does not name sneaking into the lifecycle window). The stale
K = 3 wording in RULES.md and CREDIBILITY.md — the retired tap
schedule's sleep, still riding the law inventory long after the
tap mode died — was caught by this move's own doc sweep and
replaced by the current law in the same commit.

Instruments: the floor probe's rows + the certificate row
(sm_economy.py, riding the supermassive full lane before the
strace window) + the local dry-run's controls
(scripts/dev/dryrun-economy.py — the sneaked sleep, the extra
write lane, the phantom node, and the torn batch all caught RED
by the real judges).

### night-frontier-Z14, move 2 (2026-12-28) — the cross-battery closure: the witness tax explained by the tap's own execution

Z9 measured the tap's presence (the ABBA level contrast over the
host's own input path); Z1 measured the tap's execution (the
kernel's own bpf_stats clock). Two instruments over the same
physics, never once compared on the same window — the tax was
pinned, but not EXPLAINED. The closure rows ride the witness
battery's own ABBA window with the kernel's accounting armed: the
walk's last attach loads a FRESH program whose whole-life run_cnt
and run_time_ns are exactly the last phase's dispatches, so the
expected tax — 2 dispatches per press pair at the kernel's own
measured average — derives from the same window the level
contrast measured. The law, with its scopes stated: the tap's own
measured execution is a FLOOR of the tax (the host's path pays it
inside the pair-spanning interval by construction — a tax below
its own floor past a labeled 5 us slack is the contradiction that
catches a broken estimator or an accounting that never saw the
window, red), and the residue above the floor rides inside a
labeled 40 us band (the fentry trampoline's own dispatch cost —
the unmeasured residue of a run-time clock that brackets the
program body alone — plus the loaded-day marginal cost the Z11
first-swing record taught). The negative tax keeps its Z9 lane:
published as the noise-floor finding, never red. The
accounting-window cross-check pins that the kernel's own run_cnt
covers the probe's dispatches (one iteration is 4 — the defensive
release's pair plus the press's pair; only the press's 2 ride
inside the w_r bracket) before any comparison rides it. The
closure lives in its own module by the pacing.rs discipline (one
concern one file): sm_closure.py, the witness battery's window
arming the clock and handing the level contrast over.

Instruments: the closure rows (sm_closure.py's `closure_rows`,
riding the witness battery in the supermassive full lane, the
kernel's accounting armed and restored by the leave-no-residue
law) + the accounting-window cross-check + the local dry-run's
controls (dryrun-witness.py — the agreeing instruments green, the
below-floor and above-band disagreements caught RED, the negative
lane admitted, the foreign run_cnt refused).

### night-frontier-Z14, move 3 (2026-12-28) — the mutation-minimality certificate: every instruction of the tap's body, proven load-bearing

The flagship of the owner-approved menu: Z1 counted the body and
Z10 row D machine-checked its shape — but "no dead weight" was a
claim about effort, not a property with a witness. Now it is a
property, in two halves:

1. **The static law (whole-space, the certificate).** A
   conservative dataflow liveness over the binary xlated image
   (read through the kernel's own info syscall, the sm_tap ABI
   law): every instruction must carry a side effect (a store, a
   helper call, the exit), a control effect (a conditional
   branch; a ja whose target is not the next slot), or define a
   register a live read reaches before any redefinition. An
   instruction none of those reach is provably NOP-removable —
   and its existence is red, named by its slot. The scopes,
   stated: conservative by design (control effects live by law;
   value-identity redundancy out of scope) — a green row proves
   the absence of PROVABLY-dead instructions, never the absence
   of all redundancy.
2. **The dynamic drill (the witness, per instruction).** Every
   word of the ORIGINAL body — the tracked prebuilt ELF the
   loader itself embeds, its map relocations naming the three
   maps by symbol, loaded exactly the way the estate loads it
   every attach — is mutated to the canonical eBPF NOP (mov64
   r0, r0) and reloaded through the kernel's own BPF_PROG_LOAD,
   the relocated map ldimm64s patched to the drill's own fresh
   fds in the verifier's own pseudo-fd form. (The xlated image —
   the static law's subject — is JIT-source, not re-load-source:
   the live run published the verifier's own words, "pointer
   arithmetic on map_ptr prohibited", the verifier's map_value
   folding refusing its own rewrites as a fresh program — so the
   drill rides the source body, the claim the estate can act
   on.) A body the verifier refuses is witnessed by the verifier
   (its own words in the provenance lane); a body that loads is
   attached BESIDE the estate's own tap (the plane stands, the
   tap's gate off — the estate's ring and ledger untouched) and
   run through the whole probe battery: the kind law (an MSC event
   carrying KEY_Q's own keycode), the value law (autorepeat),
   the gate law, the domain law (F1), the echo law (the armed
   arrow), the record's exact shape, the timestamp's monotonic
   window, and the dropped lane under a REAL overflow (a
   4096-byte ring, 170 records, 200 of demand). A mutation that
   loads AND passes the whole probe is the contradiction row,
   red — the analysis or the probe is lying.

The control reload (the unmutated body) must load, attach, and
pass the whole probe before any mutation rides. The live
harvests taught the drill its shape, scar by scar — the
deferred-import lesson, the 5.1 conditional family, the mmap
keyword law, the ABI-never-derived-by-hand law, the mask law
(the opcode rides low, the imm rides high), the ELF body (the
xlated image is JIT-source: the verifier's own map_value folding
refuses as a fresh program), the full-domain sweep (the probe
must type the whole 50-key law — every range's both directions
— or the untested ranges' checks ride unwitnessed), and finally
the RESIDUE CLASS: the survivors of the full matrix are the
lookup-null guards (`jeq r0, 0` after a helper call) and the
lookup-key prep unit (the `mov32 rX, K` constant and its stack
store `stx [r10+off], rX`) — mutations whose effect rides states
a black-box probe cannot induce BY CONSTRUCTION (null returns on
compiled constant keys against maps that always carry the
slots; the stale key or stack value being the kernel's own
deterministic garbage — the live harvest proved it across
kernel lines: the SAME store-word mutation was probe-caught on
the 7.0 runner (the garbage lands out of range) and clean on
the 6.6 leg (the garbage lands on a working slot), one
instruction, two kernels, the difference the stack's own init).
The residue is a NAMED, DECODED admission rule — every clean
survivor is matched against it, admitted with its bytes and its
class named, and anything outside it stays the contradiction,
red. The first fully green fleet run (2026-12-28, every lane,
the runner host and all five KVM legs): 43-46 verifier-refused,
40-41 probe-failed, the residue admitted by name — every
externally-inducible lane witnessed, the kernel itself the
judge. The estate's
own accounting cross-checks ride the instrument row: the binary
image's instruction count against the dump's, the info tag
against bpftool's (the Z13 seal discipline), the map roles by
kernel shape. The module split is the pacing.rs discipline: the
pure analysis and the verdict judges live in sm_minimal.py
(dry-run-pinned, never seeing a kernel), the live lane (the
ctypes bpf(2) surface, the probe device, the protocol) in
sm_mutate.py.

Instruments: the certificate row + the control row + the
per-slot witness table (sm_minimal.py's battery, riding the
supermassive full lane right after the tap battery) + the local
dry-run's controls (scripts/dev/dryrun-minimal.py — the dead
mov, the ja-to-next, the mid-pair landing, the missing exit, and
every probe-verdict breach kind all caught RED; the dry-run's
own first drafts planted two genuinely-dead instructions in the
"healthy" fixture and the analysis caught both — the controls
prove the certificate by catching their own author). The first
live run taught the deferred-import lesson: the battery defers
its live-lane import to the call seat, and a name pr_inject
never exported (UI_SET_ABSBIT) died on every KVM leg, never at
home — the dry-run now imports the live lane whole at its own
seat, the control row the lesson's own scar. The second live
run taught two more, both the certificate catching its own
author: the classifier enumerated the conditional-jump opcodes
and missed the 5.1 family (JLT/JLE/JSLT/JSLE — the very ops the
domain checks compile to), reading ten load-bearing range pairs
as dead until the self-explaining row printed their bytes and
the pattern was unmistakable; and a positional PROT in the
mmap flags seat was an EINVAL on every kernel. The opcode list
is gone (the jump CLASS itself is the law — every non-ja,
non-call, non-exit op is conditional), the mmap rides keywords,
and the dry-run carries the whole 5.1 op family as fixtures.

### night-frontier-Z14, move 4 (2026-12-28) — the self-calibrating tail: the adaptive profile's name finally true

The owner approved the menu's precision-to-the-limit lane: the
adaptive profile shipped a fixed 200 µs tail since
night-masterzen-2 — the word promised adaptation, the number was
a constant. The deepening keeps every surface (the three profile
names, the sheet's row, the [zxq] grammar, the nominal pins) and
makes the NAME true: at boot the player measures the seat's own
raw wake jitter once (24 absolute clock_nanosleep waits of 2 ms,
no spin, ~48 ms one-time, before the scene connects) and adopts
the measured worst plus a labeled 50 µs margin, clamped into the
family's own span [50 µs, 600 µs] — the floor keeps the spin's
dignity, the cap is the low-latency profile's own ceiling
(adaptive never out-spins the gamer posture). The nominal 200 µs
stays the law before any calibration, the law a mid-session
switch rides when the boot ran another profile (one number per
boot, no click ever blocks on a 48 ms calibration), and the law
every fixed-tail pin still names. The other two profiles keep
their fixed tails — their contract is a number.

The guarantee the law buys, scopes stated: with the tail at the
seat's own measured worst-plus-margin, the median overshoot lands
in the clock-read granularity class BY CONSTRUCTION on any seat —
the fixed 200 µs only bought that on seats whose jitter rode
under it. The margin absorbs the tail risk a 24-sample window
cannot see (the empirical worst is a sample of the distribution's
worst, not its bound — labeled, stated). The whole-space proof is
the pure law's arithmetic (bounds and coverage for every input,
u64::MAX's saturating path pinned); the per-seat guarantee is
measured: the test lane's own seat read a worst raw wake of
62,463 ns, adopted 112,463 ns, and landed a 141 ns median
overshoot against the raw wake's 54,928 ns — the same
clock-granularity class as the fixed tails at 44% less spin than
the nominal.

The honest-ledger law rode along: the verbose setting diff's
engine line now prints the LIVE tails (the numbers the click
actually lands — adaptive reads its boot calibration), never the
nominal when the live is another number; the boot's calibration
line names the sample's worst, the adopted tail, and the span.
The diff pin holds the guard since its words read runtime state
(the test-wide guard's own law).

Instruments: the pure-law pins
(the_calibration_law_is_bounded_and_covering — the boundary
cells, the saturating path, the coverage and monotonicity laws) +
the cache pins (the_adaptive_tail_cache_answers_the_boot) + the
measured row
(the_self_calibrated_tail_buys_its_precision_measured — the same
class law the fixed-tail table carries, re-run under the seat's
own tail) + the boot's verbose line + the guarded diff pin
(test/inject_tests.rs, test/commands/player_tests.rs;
src/inject/calibrate.rs the one-concern-one-file home).

### night-frontier-Z12 (2026-12-28) — the tornado drill: the zero-drop law's dirty half, drilled live

The zero-drop law has two halves: the burst half (arithmetic,
kani-proven — the ring holds the whole demand) and the sustained
half (the counted ledger plus the anti-tornado resync,
night-masterzen-4). The clean half is drilled everywhere (the
survival battery's flat ledger through churn and S3). The DIRTY
half — the consumer stalled past the ring's capacity, the ledger
growing, the resync lifting everything held, the desktop NOT
dragged — had never been drilled with intent: the one live drop the
estate ever observed was an accident (the 6.8 leg's 214 under an
unpaced injector), and the resync's own words were never judged on
the wire. The drill (scripts/supermassive/sm_tornado.py, riding the
full lane right after the storm), one player, one window:

1. **A real held finger** — KEY_LEFT down with no release (the
   default layout of that night planted bubbles for the four
   arrows only; since night-cybermaster-7 the fresh pad is the
   a/b/c/d pointer row, and the drill plants its own arrow layout): the touch lane
   presses the left bubble's finger (the virtual touchscreen's
   BTN_TOUCH answers 1 on its own wire, EVIOCGKEY on the node's
   fd) AND the bubble's injected arrow is down on the pointer's
   own wire (KEY_LEFT answers 1 on zenictra-virtual-pointer) — the
   exact desktop-drag state the resync exists to lift. The witness
   that what follows is lifted was genuinely held.
2. **The stall** — the player's OWN pid (read from the control
   map's PLAYER_PID slot, the same lane `off` wakes) takes SIGSTOP;
   the held finger stays on the wire (the kernel's device state
   persists while the owner is stopped).
3. **The storm** — full-speed presses through the real tap while
   the consumer is stopped: the ring fills (2730 records by the
   single-sourced arithmetic), the reservation fails, the tap
   COUNTS the drop in the overflow ledger; the loop stops at the
   first growth. The construction row rides beside the reading
   (sm_storm's own capacity arithmetic — the demand past the
   derived capacity is the shape, not luck).
4. **The resync** — SIGCONT; the player's loop reads the grown
   ledger and lifts EVERYTHING: the anti-tornado resync's own words
   on its stdout AND both wires flat (the touchscreen's BTN_TOUCH
   0, the pointer's held arrow released) — every half or it is not
   proven.
5. **The recovery** — a fresh press (KEY_UP) after the resync
   lands its own down AND up on the wire: the player answers, not
   merely lifted.

The honest row: a drill that cannot make the ledger grow is the
instrument's own red, never a silent pass (the overflow the drill
exists to cause must be caused). Instruments: the drill's rows in
the supermassive full lane + the local dry-run's seventeen controls
(scripts/dev/dryrun-tornado.py — every negative shape caught,
plus the live refusal lanes naming their absences on a seat with
no tap).

The drill's live rounds, recorded: nine pushes to green, every red
named by the log itself — the held letter touched nothing (the
default layout of that night planted arrow bubbles only; the drill
plants its own); the seat's shared config
home is the render metrics' letter layout (the drill plants its own
arrow layout); the input core silently drops an undeclared key (the
drill spawns its own arrow-capable injector); the first config's
1920x1200-scaled positions put a bubble's center past the seat's 720
edge (the player named the refusal); the storm's unpaired keydowns
replayed a held state after the resync (the pairs balance); and the
release wait returned the raw bit while the caller read it as the
verdict (a false red on a lifted wire). Every lesson lives in the
code's comments where it bit.

The same night's second move, the WAKE-SEAT WITNESS (the latency
physics' environment half): the ledger publishes the wake's
bimodality (a blocked poll ~150-190 us, an already-readable ring
~3 us) but never answered WHERE the wake landed — the seat's input
IRQs, the injector's own CPU (the context the fentry body actually
ran in — uinput's write path carries no IRQ, the writer's core is
the tap's seat), the player's allowed CPUs, and the player's
last-run CPU sampled against the injector's. Published as
observations, unpinned (the same discipline the wake and decision
medians ride); the per-wake CPU stamp inside the ring record is
the parked deeper lane (the record's ABI, the owner's word).
Instruments: the seat rows riding the latency battery's untraced
window (sm_latency.py `_seat_rows`) + the dry-run's controls
(scripts/dev/dryrun-latency.py — the planted interrupts table,
the quiet seat, the live affinity and last-run readers).

### night-frontier-Z13 (2026-12-28) — the admission seal: the kernel's own verdict, sealed per attach

The verifier's own verdict over the admitted object, sealed — the
transparency log's depth move. The estate pinned the admission
COST (night-frontier-Z2, the processed instruction count) but
never sealed the admission IMAGE: nothing bound what the kernel
actually admitted to what the log said ran. aya's typed surface
keeps the successful verifier log internal (`retry_with_verifier_logs`
drops the String on the Ok path — read in the pinned aya 0.16
source), so the honest seal is not the verifier's prose but the
kernel's own digest: `bpf_prog_info`'s program tag, the digest the
kernel computes over the admitted instruction stream, load-stable
on a kernel line. Landed as the transparency log's v2 grammar:

1. **The seal in the record** — the loader reads the live
   `ProgramInfo` the moment the program loads (the tag, the
   processed-instruction count, the translated and JIT image
   lengths) and seals them into the attach record: `v2 <timestamp>
   <commit> <tap-b3> <sig-state> <chain-step> <seal> <prev-b3>
   <record-b3>`, the seal `tag:verified:xlated:jited` or `none` (an
   honest gap when the seat could not answer — the log is
   evidence, not a gate; no query failure may block an attach).
   The v1 grammar replays byte-exact (the pre-seal hosts keep
   their history whole; one chain carries both eras by digest, the
   seam invisible to the replay).
2. **The drift battery's seal rows** — the live tag read off the
   pin's own fdinfo (`prog_tag`, the same value the kernel
   printed), the attestation record judged against it (the log
   and the kernel agreeing; the kernel is the truth, the log is
   the evidence — a record that disagrees with the live pin names
   itself), the chain replayed live through the product's own
   `sig` verifier, and the tag pinned per kernel line — exact by
   nature (a hash admits no band; any difference is the drift:
   the verifier's rewrite moving under the same object). The first
   live harvest (2026-12-28) baked the table and taught it its own
   law: the tag follows the VERIFIER FAMILY — the 6.x LTS lines
   (6.6, 6.8, the 6.12 RT) answer one digest, the 7.x lines (the
   7.0.0-56 guest AND the 7.0.0-1020-azure runner, two builds on
   one line) answer another; the verifier's own rewrite of the same
   object is the family property the table publishes.
3. **The player's held-fd surface (the syscall allowlist's
   sibling at the fd layer)** — the daemon comparison censuses
   ydotoold's held fds by category; the player — the estate's own
   only long-lived surface — was never censused. The resource
   contract session now censuses the landed, quiet player's held
   fds by category (the design's own shape: the bpffs pins, the
   uinput nodes, the wayland socket, the memfd canvases, the wake
   pipe, the harness's stdio, anon inodes), and every held socket
   is judged against the kernel's own unix table (the wayland
   socket's family; a held socket whose inode is ABSENT from it is
   another family entirely — the smuggled listener). An fd
   outside the categories, or a socket outside the family, is red
   with the target named. The first live run caught exactly the
   shape the census exists to name: the player's fd 2 holding the
   battery's own stderr capture (the harness's fd, not the
   player's design) — now the named `harness` category (a file
   under the session's own workdir), judged honestly instead of
   silently passed or falsely redded.

Instruments: the attest-log pins
(`test/ebpf/attest_log_tests.rs` — the v2 round-trip, the v1
replay, the mixed-era chain, the edited seal, the malformed token)
+ the seal battery's rows (`scripts/supermassive/sm_drift.py`
`_seal_rows`) + the local dry-run's controls
(`scripts/dev/dryrun-admission.py` — twelve controls, every
negative caught) + the living ledger
([VERIFIER_DRIFT_LEDGER.md](VERIFIER_DRIFT_LEDGER.md)'s seal
table) + the fd census's row in the resource-contract session
(`scripts/resource-contract/resource_contract.py` `fd_census_row`)
+ the engine's own selftest
(`scripts/resource-contract/resource_contract_selftest.py` — the
categorizer's every shape, the unix-table parser over a planted
table, the judge's clean and smuggled shapes).

### night-caffeine-2 (2026-12-27) — the krypton coverage, the crystal-cut cell, the retired header, the dynamic footer, the rule margins

The owner's five asks, landed and pinned. The oQs face renders as
STROKES: disks at the ink cells' centers, capsules along the
4-adjacent pairs (stems pixel-exact at every scale), thin bridges
across the diagonal pairs (the curves' joints), every device pixel
paying a one-pixel band over the exact signed distance, sampled
once per glyph and cached, composed SRC-OVER (the twin's
half-alpha overwrite — a soft edge that punched a hole the
compositor showed the desktop through — was the audit's own find).
The set-master's cells wear the crystal cut: a chamfered octagon,
a machined 1 px bevel (a bright lip, a dark seat), tuned against
the rendered sheet three times. The header's grey band and the
copyright row retired (the panel's black is the strip's face; the
identity moves to the footer); the version footer is dynamic end
to end — `v{package} ({commit})` and the author's line, both cut at
compile time; and every border line breathes SHEET_RULE_MARGIN
(the owner's 2.5 px, rounded up to the integer grid). Instruments:
`font::glyph_field` / `font::krypton_pixel_alpha` +
`paint_glyph_field` / `paint_cell_crystal` + `blend_over` + the
field tests (the scale-1 bits, the stem sharpness across scales
1..8, the band's half-edge arithmetic, the continuous coverage,
the inward-only corners) + the crystal pin (byte-exact on the
close cell) + the margin pins (the breathing arithmetic) + the
A/B bench (1.54 -> 2.72 ms/frame, ~368 fps ceiling, 4.4x inside
the 60 Hz budget) + the contact sheets looked at each iteration.

### night-cybercryo-22 (2026-12-26) — the oQs smooth twin: the face's curves as strokes

The owner's question — "can it be made smooth without a boxy
rendering? is that a limitation?" — answered: not a
limitation. The buffer already carries per-pixel alpha; the boxes
were the 5x7 grid's own law. The twin derives 2x from the source
face (no-removal, diagonal bridges), a coverage ink law softens the
boundary, and the blit is box-compatible — no layout moves. The 9
against the g re-measured on the twin (the rim's straight columns
against the sweep's left reach), the bridges pinned on the o, the
coverage values pinned, and two contact sheets rendered and looked
at. Instruments: `font::smooth_rows` / `font::smooth_coverage` +
`paint_glyph_smooth` + the font smooth tests
(`the_smooth_twin_keeps_every_source_pixel_and_adds_bridges_only`,
`the_smooth_twin_connects_the_curves_and_keeps_the_line`,
`the_smooth_coverage_law_names_its_own_values`) + the whole-letter
and lift pins restated per seat (`smooth_full_ink`,
`smooth_top_row`).

### night-cybergym-13 (2026-12-25) — the measured precision, the brand flash, the bubble animation

The owner's asks, translated: verify the precision for real (not a
gimmick); harden the multitouch engine so a blank/no-touch state can
never breed a ghost touch; delete the four opening animations except
the black-hole birth and build ONE masterclass branding opening; give
the bubbles and the buttons four synchronized animations, the default
the scarce one, below canvas-screen-autodetect, applied realtime on
the click. Landed as four lanes with their instruments:

1. **The precision, re-measured live.** `cargo test --locked
   the_engine_profiles -- --nocapture` on this sandbox: the raw wake
   lands a median 55,592 ns late (p99 75,404, worst 82,832); every
   engine profile lands ~140 ns (balance 139, adaptive 142,
   low-latency 138) at its printed CPU price (68/149/548 µs per
   wait). The ~400× tightening is the clock's own reading, not a
   claim. Instrument: the pinned
   `the_engine_profiles_buy_their_precision_measured` and the
   end-to-end click battery in `scripts/proof/`.
2. **The ghost-touch hardening.** The per-slot MASK book (not a
   count) is the wire's truth; a ghost lift is a no-op, a re-press
   never double-books, `lift_all` always sweeps. The new pin
   `a_blank_screen_never_raises_btn_touch` walks the whole 50-key
   domain — no blank press or ghost lift can leave BTN_TOUCH riding a
   1. The engine was at peak; nothing was re-architected.
3. **The brand flash.** The four ambient openings are deleted; the
   opening is THREE doors — oQs (the default; spelled o-flash until
   the night-cybercryo-1 rebrand), oqs-laser (night-cybercryo-21:
   a dim violet beam drops the canvas's center column first and the
   word's own ramp starts at the landing — instrument:
   `the_oqs_laser_clock_drops_then_hands_the_word_its_own_clock`,
   `the_oqs_laser_paints_the_beam_before_the_word`) and
   blackhole-birth. `oxyzenQ-systems` at the canvas's center, only
   the Q in #A855F7, up to the 112 px cap, a flash in (180 ms), a
   hold (700 ms), a slow fade (2.2 s), then the bubbles. Instrument:
   `the_brand_flash_flashes_holds_and_fades_slow_to_nothing`,
   `the_brand_word_paints_the_lone_q_in_the_brand_purple_and_the_rest_white`,
   `the_brand_word_caps_at_112_px_and_fits_a_narrow_output`.
4. **The bubble animation.** One motion law for every pressed
   bubble and every pressed window cell, on one clock, six doors
   since night-cybergym-14 (halo-shimmer the default since
   night-cybergym-16 — the luxury one, its counter-breathing rings
   made REAL that night, aurora-lift, ripple, pulse, comet,
   liquid-sink — the mirrored sink-and-rise over a real pool), the
   sheet row
   below the canvas presets, a click applied REALTIME (no reload)
   and saved with the sheet. Instrument:
   `the_press_motions_stay_in_their_lanes`,
   `a_pressed_bubble_lifts_its_ink_and_the_release_lands_home`,
   `the_bubble_animation_row_rides_below_the_canvas_and_above_the_opening`.

The honest notes are in [the audit record](audit-night-cybergym-13.md):
`ebpf-prebuilt/` is tracked and parity-gated; byte-for-byte parity
with the zyntralium reference is not verifiable from a sandbox that
cannot reach the private sibling, and no such claim is made.

### night-cybergym-12 (2026-12-25) — the touch lane, the honest ledger, the two on modes

The owner's asks, translated: the four opening animations from the
cybergym-11 task "are nothing — no effect at all" — the ambient
openings paint nothing; the close/turn-off split "needs a fix";
"the verbose lane is lying, not honest: I changed the scheduler
engine and several other key settings and none of it appears in
the verbose ledger ... so now I want to split the 'zenictra on'
function into a non-debug clean mode vs 'zenictra on -v/--verbose'
fully depth debug"; and the Wayland ask ("make the most of
Wayland's limits ... besides multitouch, what else is sharp and
rare?"), plus the five-finger measurement to document. Landed as five
fixes with their pins:

1. **The dead wake clock (the breath).** `wake_ms` answered None
   while the zenith-breath opening waited for its 1.2 s of post-
   input quiet, so the player's poll blocked FOREVER on the wake
   pipe and the tick that starts the breathing never ran — the
   world never breathed. The wake now answers the hold-off's own
   remaining milliseconds (a 1 ms floor, never a spin).
   Instrument: the pure `breath_hold_off_ms` pin (the full quiet,
   the half, the floor, the re-arm) + the existing wave/amplitude
   pins untouched.
2. **The touch lane (the Wayland lever).** The overlay bound only
   `wl_pointer`; a touchscreen's fingers reached it only through
   compositor emulation, and a touch-only seat not at all — the
   pointer-driven ambient modes had no pointer to see. The seat's
   touch capability now binds `wl_touch` (the once-only law), and
   the first finger on the overlay is ADOPTED: its Down the press
   (the entry sample, then the button lane), its Motion the follow,
   its Up the release, Cancel a clean lift. The button, motion, and
   frame lanes moved into three shared methods — the mouse and the
   touchscreen drive ONE verdict, never two drifting copies.
   Instrument: the pure `touch_adopt` pin (the first finger adopted,
   a second never stealing the lane, the lift freeing it) + the
   existing paint pins (the dust, the trail, the breath).
3. **The close fade (the consistency law).** `close` folded the
   floating window instantly while `turn-off` faded the layer out —
   the owner called the split inconsistent. The close now paints
   the panel out over a 180 ms ease-out ramp (the whole panel —
   rim, black scrim, every row's ink — easing out together) and
   folds the menu at the bound, where the frame clears the press
   and form state the action tail never saw; a closing panel is
   deaf mid-ramp. Instrument: the pure `window_fade_alpha` pin (1.0
   at the press, 0.0 at the bound, monotonic, ease-out) + the
   paint pin (the scrim's alpha: full, partial, nothing).
4. **The storm knee's own window.** The drain-knee row measured the
   whole letter stream — banner letters included — and the clean
   `on` banner moved the whole family off the pins baked from the
   old banner's counts (372..383). The instrument now counts the
   STORM's letters (the arrivals after the injection began); the
   fixed readings named the family (193..196 keys/s across the
   runner host and every E2E guest, 500 storm letters over
   2.5..2.6 s, no tail), and the table re-centered on the measured
   family (pin 195, band 25 — a labeled engineering margin).
   Instrument: the knee row itself, published every push on every
   leg, and the re-centered run's green.
5. **The two on modes and the honest ledger.** Bare `on` is the
   CLEAN lane (the brand, the scene, the bubbles, the opening, the
   gate); `on -v/--verbose` is the DEPTH lane (every build, kernel,
   Wayland fact — the socket, the negotiated versions, the pinned
   tap, the sealed-config verdict, the virtual touchscreen's
   declared slots — plus the live setting-change ledger: every
   change the sheet takes printed old to new, the engine above all
   with both spin tails). The flag rides the `on` verb alone (an
   owner-sanctioned exception to the no-new-flags law — the
   separation the owner asked for). The loaded-session banner names
   the session it loaded. Instrument: the CLI parse pins (the short
   and long spellings, the non-global refusal) + the pure
   `setting_changes` diff pin (five fields named old to new, no
   change no line).

The Wayland lever inventory and the five-finger ceiling's honest
diagnosis live in
[WAYLAND_LEVERS.md](WAYLAND_LEVERS.md); the full record in
[audit-night-cybergym-12.md](audit-night-cybergym-12.md).

### night-cybergym-2 (2026-12-23) — the engine, measured; the graph, policed on four axes

The owner's ask: prove the three oxyzenQ-77ADC profiles are
real, not gimmick — "we have to measure it" — and harden the
dependency graph to near-zero supply-chain risk. Landed as two
instruments and one honest fix:

1. **The measurement** — `the_engine_profiles_buy_their_precision
   _measured`: the precise wait itself, 150 timed waits under four
   tails (the 1 µs floor = raw nanosleep wake jitter, the control;
   and the three shipped profiles). The table (docs/ENGINE.md):
   raw wake lands a median 55 µs late; every profile lands
   ~152 ns late — the clock-read granularity, a ~365× tightening,
   measured on the engine's own clock. The CPU price column is
   measured too (68–549 µs per wait, the process-cpu clock),
   because the honest FAQ prices the spin instead of hiding it.
   Two pinned laws: the 600 µs tail must beat the raw wake's
   median, and must pay its CPU on-CPU — both CI-stable on a
   shared runner.
2. **The instant-switch fix** — the gap the measurement flushed
   out: the engine row's handler changed the STORE but not the
   live spin tail (the atomic re-tuned at boot and session save
   only), so "retooled live" was half-true. The click now calls
   `set_spin_tail_ns` on the spot; the seam pinned by
   `the_engine_profiles_retune_the_live_tail_deterministically`.
3. **The graph gate's fourth axis** — the licenses law: the audit
   lane ran advisories/bans/sources but never `licenses`, so the
   permissive-only tree was unpolicable. Now a closed allow-list
   (MIT/Apache-2.0/Unicode-3.0/Zlib/Unlicense/CC0/MIT-0/
   LLVM-exception + AGPL-3.0-only + the root's own commercial
   door as the sole exception) — a copyleft arrival fails the
   build. `multiple-versions` tightened warn to deny: the Linux
   resolve must be monomorphic (one version of any linked crate;
   the only skips are target-gated windows families that never
   compile here). The receipts landed in the README for the
   skeptic: the binary's whole dynamic link table is the C
   runtime (no libX11, no xcb, not even libwayland — the raw
   socket is spoken in-tree), and no fork/daemonize/dbus exists
   in src/. The vendoring question was answered honestly: 94 MB
   of vendored sources was weighed and refused — the lockfile's
   per-crate SHA-256 plus `--locked` everywhere plus immutable
   registry versions already close the replaced-release vector,
   and the weight was not worth the noise (the analysis lives in
   the night's audit doc).

### night-masterzen-4 (2026-12-23) — the theme lane: six whole looks, one netral window

The owner's ask, verbatim: "total ultimate focus for theme style
floating window control center for zenictra, the 6 theme options"
— landed as the window's own deepening (no verb, no flag, no
version bump, no kernel state grown):

1. **The six themes** — whole-look presets, each one gradient PAIR
   (the start every bubble and the console paint from, the end it
   walks into), the owner's four (spaceship — deck steel into hull
   black; z-cyber-blade — the cyan blade; neon-purple — the
   shipped brand pair, the DEFAULT; laser-nanoseconds — the
   coherent green beam) and the agent's two (mariana — deep-ocean
   steel into trench black, the ledger's own depth rule;
   terminal-amber — the CRT phosphor the consoles before this one
   glowed). Every pair distinct; the default byte-identical to the
   shipped constants so a fresh install paints exactly what it
   always painted. Instrument:
   `the_six_theme_pairs_are_distinct_and_the_default_is_the_shipped_look`.
2. **The window's theme row** — under `[advanced]`, six cells, one
   click each, the pair applying REALTIME (every bubble's gradient
   on the next frame), the active color following the theme's own
   start (the swatch lane stays coherent), `[active]` naming the
   picked one, the label carrying the live theme. The row cost the
   window its old pitch — the compact 26 px rows keep every lane on
   the owner's 1200-tall canvas, the battery's pinned row centers
   re-derived from the pure builder. Instrument:
   `the_theme_row_carries_the_six_presets`, the re-pinned battery
   rows.
3. **The netral window** — the panel's scrim is PURE BLACK
   whatever the theme (the owner's law: "background floating
   window keep netral blur/solid gradient pure black, to avoid
   conflict colors" — the old scrim lerped the active color toward
   black, so a warm theme would warm the window behind its rows; a
   compositor blur is not a thing a shm renderer can buy honestly,
   so the solid is the law). Instrument: the paint pin's
   pure-black scrim.
4. **The boot law** — the picked theme's end wins over the config's
   legacy `[global]` gradient at scene seed (the color lane's start
   refinement layered on top), so a theme rides every boot, not
   just the session that picked it. Instrument: the pair purity pin
   + the CI battery's boot (the player seeds from the store every
   run).

### night-masterzen-3 (2026-12-23) — the [Q] face and the one complete window

The owner's engrave, landed as the set-master's whole estate in one
place (no version bump, no kernel state grown):

1. **The [Q] face** — the set-master console's strip says `[Q]`
   (the brackets night-compact-1 cut, the uppercase Q the glyph
   table's own), the single-click door to the window. Instrument:
   `the_console_paints_the_q_face` (the ink-count pin at the
   owner's canvas, the miri-sized twin beside it).
2. **The oxyzenQ-77ADC window** — ONE complete floating panel, CENTERED on
   the canvas (even-width panel law: the center is the center),
   the same rounded-box craft (radius 14) the menu windows always
   carried; the three sections (`[main]`, `[advanced]`,
   `[program]`) carry every lane the four-pill menu, the tree
   sheet, the color lane, and the sessions browser used to carry
   — every row realtime, the window staying open across its own
   cells (the tuning law), the entry strips (hex, session name)
   replacing it while one stands and returning on commit. The
   retired surfaces' pins retired with them; the window's own
   carry the proof. Instrument: `the_window_centers_on_the_canvas`,
   `the_window_carries_every_lane_the_owner_engraved`,
   `the_window_paints_its_panel_labels_and_cells`.
3. **The two new shapes** — orion (the four-point star, the L^0.6
   ball — a diamond whose sides pull concave) and box (the plain
   square, the inscribed law), the style vocabulary now seven; the
   owner's display words parse as aliases (the file spelling stays
   canonical). Instrument: the seven-style cell pin, the
   style-cycle walk, the parse-alias pin.
4. **The canvas presets** — the settings store carries `WxH`
   presets (the 1920x1200 default the floor law, at most ten, the
   active one the default layout's coordinate space — a fresh
   bigger machine spreads the pad through
   `Config::default_config_for`); the window's canvas row names
   the LIVE output (the machine's truth, read from the compositor;
   night-cybergym-4's adaptive law retired the `add-custom` /
   `del-custom` cells — the OS's own condition is the truth, the
   kernel is the limit, and the preset table is the file's own
   curated lane). Instrument:
   `the_canvas_cells_and_their_floor_law`, the store round-trip
   with canvases, `default_config_for`'s scaling pin.
5. **The layout-edit lane** — the window's count steppers
   (`add-bubble+` the next free letter at the spawn cascade,
   `del-bubble-` the deterministic last) and `save-setup` queue
   the whole live layout through the player's config write (its
   own lane beside the session load, its own honest message —
   and since night-kafein-1 the write is DIFF-GATED: an
   unchanged estate answers `Unchanged` and never touches the
   disk, so a repeated save click while nothing moved costs
   nothing). Instrument:
   `the_next_free_letter_walks_the_key_domain`, the
   action pins, `the_diff_law_skips_the_write_when_no_byte_moved`.
6. **The active-session lane** — the saved/loaded name becomes the
   active one (the `[active]` mark follows), `del-session` frees
   it (the dim law: no active session, no delete), the empty list
   legal. Instrument: `the_session_pills_carry_the_active_mark`.
7. **The turn-off lane** — `turn-off-zenictra` walks the scene's
   own clean teardown (the compositor-gone path's exit), the tap's
   on/off staying the CLI verb's lane. Instrument: the TurnOff
   action pin in the every-lane battery.

### night-compact-1 (2026-12-22) — the compact tree sheet and the console that wears the theme

The owner's 8/10 rating landed with a concrete report, and every
word of it measured true in the code. The set-master's settings
sheet surfaced as one flat row of independent pills, and three of
its controls were dishonest by construction:

1. **The engine pill cycled invisibly** — `adaptive` became
   `low-latency` with nothing on the screen ever naming which
   profile was live (the owner's report: "I touched nothing,
   no effect"). The sheet now expands the engine row to a PICKER: the
   three oxyzenQ-77ADC profiles with the active one carrying its `[x]`
   mark, one click apart, the row's own word carrying the live
   value (`engine: low-latency`).
2. **The size pills were a duplicate look** — the words "size-"
   and "size+" painted IDENTICALLY: the glyph table had no `+` or
   `-`, so both operators rendered as nothing and the owner read
   two buttons doing the same unnamed thing. The font grew six
   marks (`[`, `]`, `+`, `-`, `:`, `.`) and the settings became
   steppers: `[ - ] 48 [ + ]`, `[ - ] 1.0 [ + ]`, operators
   visible, values live.
3. **Every setting floated as its own box** — the owner drew a
   better shape: ONE panel, one package, tree-like. The sheet is
   the compact TREE now: a single floating panel under the
   console, seven rows with their live values, a row's click
   expanding its own options inline below it (the accordion — one
   row open, the panel stays compact), cells wrapping within the
   panel when the options outgrow a line. The color row carries
   the saved swatches (the fill is the color, the active one
   carrying the mark), the typed-hex door, and the drop.
4. **The console was a stale circle** — the set-master button
   hardcoded the original circle silhouette whatever the theme
   ("never stale"). It paints with the same shape SDF a bubble
   paints with: hexagon theme, hexagon set button, realtime.

Instrument: the scene tests' tree pins (twelve cells — seven rows
plus the expanded style row's five, the `[x]` on the active
option, the steppers' operator words, the swatch widths and dim
laws, the inline-expansion geometry) + the paint pin that counts
the console's fill per style (distinct counts for circle,
hexagon, and the cut-corner silhouette) + the font's mark pins.

### night-cybergym-1 (2026-12-22) — the depth bore: the resource contract measured for real

The owner's ask: the critical performance resource, end to end,
precision — stable and efficient near the physics limit, not brutal.
The bore found the opposite of a contract: the RRC lane had passed
green since its birth while measuring NONE of its cost dimensions.
Three defects, each named by its own evidence:

1. **The injector was a broken duplicate** — a hand-rolled legacy
   `uinput_user_dev` write with five u16s packed where the kernel's
   struct carries four and a 4096-byte pad where the legacy write
   demands its own exact size: every setup died with EINVAL on the
   runner, and the sustained/burst CPU windows skipped "honestly"
   behind it. The repair is the one-implementation law: the engine
   now rides the proof battery's own `UinputKeyboard` (the modern
   UI_DEV_SETUP protocol with the validated fallback), the same
   import the supermassive battery carries.
2. **The player died at spawn+2 s** — the runner's /dev/uinput is
   0600 root:root, and the session's player (as the regular user)
   died creating its virtual devices; the RRC workflow's install
   step never carried the chaos lane's uinput grant despite its own
   name. The grant rides now (modprobe / mknod / chmod 666), and the
   player's XDG_CONFIG_HOME rides with the session the way the
   battery's seat carries it (the M2 config law) — the session is
   hermetic in its own workdir, never the engine's inherited HOME.
3. **No liveness law** — a dead player starved the sampler, the
   starved sampler read as "too few snapshots" SKIPs, the freeze
   witness skipped, and the self-exit contract even passed at
   0.01 s on the corpse. The engine now gates every phase boundary
   on the player's own /proc liveness: a dead player is a RED row
   carrying its captured stderr (the words it died with), and the
   self-exit contract only counts when `off` was delivered to a
   living player.

The ceilings stay calibration-open by law: the first REAL
idle/sustained/burst CPU and freeze-witness numbers land with this
repair's own green run, and tightening rides the measured ledger of
that run — never a wish. They landed (run 2b44a80, the repair's own
green verdict, the report artifact its evidence): idle CPU 0.00%,
sustained at the LTS schedule 0.00%, burst at five times the
schedule 0.20% of one core, the freeze witness flat at 0 KB, peak
RSS 7448 KB over a real seeded config, and a living player exiting
on `off` in 0.22 s — the critical resource, end to end, is
invisible in use: the oxyzenQ-77ADC adaptive law buys its sub-2 ms
precision for hundredths of a percent of one core, the comfort
posture the LTS contract wants. Instrument: the selftest's liveness pins
(`player_alive`, `player_words`) + the CI session's own report
artifact, which now carries measured cost rows instead of skips.

### night-masterzen-2 (2026-12-22/23) — the realtime estate and the compactness law

The owner's oxyzenQ-77ADC ask, landed move by move (no version bump, no
kernel state grown), closing with the CI compactness law:

1. **The oxyzenQ-77ADC settings store** — `~/.config/zenictra/zen.toml`,
   the realtime settings file the set-master console drives: bubble
   style (five shapes, hexagon the default), size 12..=64, opacity
   0.0..=1.0 (zero invisible, allowed), ten saved color slots, ten
   named sessions (50 bubbles each, the owner's 50-key law), the
   oxyzenQ-77ADC engine profile. The OPSEC posture: a SHA-512 hash line
   over the file's own bytes (every load verifies, every save
   re-verifies — tamper or corruption refuses to run, named), mode
   0444 while the player is alive, and the fresh-settings verb
   `zenictra config-setup-new`. Instrument: `src/settings/mod.rs` +
   `test/settings_tests.rs`, the same danger-path refusal law the
   bubble config carries.
2. **The shape engine** — one SDF serves the five bubble styles
   (hexagon, circle, rounded square, octagon, the 45-degree
   cut-corner), the hexagon the default; the digit glyphs as ink.
   Instrument: `shape_sdf` + the pairwise-distinct silhouette pin
   (`the_five_shapes_paint_distinct_silhouettes`).
3. **The oxyzenQ-77ADC sheet** — the set-master menu's `menu` pill opens
   nine realtime settings pills (style/size-/size+/fade/solid/
   color/engine/sess/exit); every click answers on the next frame and
   persists on the player's own loop. Instrument: the pill-ink pins
   in `test/overlay/scene_tests_3.rs` (the scene family's split
   parts, night-cybercryo-8).
3b. **The deferred lanes, gone live** (the compactness round's
   continuation) — the store's three unwired abilities became the
   overlay's own surfaces: the TYPED-ENTRY STRIP (an on-screen cell
   grid — the overlay owns no keyboard by law, and the tap observes
   letters only, so the font's digits became the typing surface:
   the hex lane types `#rrggbb` cell by cell, a wrong format like
   `#ffff` refuses with the field's own indicator, the owner's
   exact words "wrong format colors", never a crash), the SESSIONS
   BROWSER (save the live layout under a typed name — "my pubg
   setup 1" is the owner's own example; click a name to load its
   bubbles; the del posture deletes, the names dimming while
   armed), and the BUBBLE ADD/DELETE lanes (a free letter with
   nothing selected spawns a bubble at the output's center and
   cascades past collisions; the menu's del pill removes the
   selected one — the owner's "add upto 50 key or delete upto 0",
   the config's own bands holding the law). The commit's whole
   verdict is a pure function (`entry_commit`), the placement is
   pure (`spawn_position`), and the strips' geometry is pure
   (`strip_surface`) — pinned by the scene lane's tests, the paint
   lane's strip pins (the interpreted twin reads at either canvas
   size), and the config lane's add/remove/load laws.
4. **The owner's three asks engraved** — the 50-key law (the
   capacity cut from 100 to 50, the bands and the messages one
   law), the 365k max-level price, and the vision quote ("ebpf for
   server? no this my vision just use i want it not for you").
   Instrument: `test/config_tests.rs` + the licensing sections.
5. **The CI compactness law (2026-12-23)** — the owner's new rule
   for the whole CI: no lane runs long past its budget until
   something cancels it. The miri lane was the violator: one job
   interpreted the whole audited scope, its paint pins cost ~2.5
   interpreted minutes PER TEST (the 921k-element canvas
   allocations miri pays element by element), and the fail-fast cap
   cancelled a healthy run 39 minutes in with the verdict unknown.
   Three instruments hold the lane inside its budget now: `--bins`
   (the doc-test lane never compiles under the interpreter — docs
   are prose, not UB surface), the interpreted twins (the paint
   fixtures shrink 64x under miri, every assertion bubble-local or
   canvas-relative so the same law reads at either size), and the
   micro-split (parallel legs at the weight seams — the runner's
   `--filter` takes a comma list, a zero-match filter fails loudly
   as the drift net). Instrument: `miri.yml`'s matrix +
   `scripts/lib/miri.sh` + the testkit interpreted twins in
   `src/overlay/scene.rs`; measured locally at the law's birth: the
   pure core 51 tests in 13 s, the scene lane 19 tests in 167 s,
   the paint lane 11 tests in 52 s. The estate grew (the scene
   family alone reached ten seats) and the loaded fleet outgrew the
   shape: night-decaf-1 (2026-12-27) re-cut the split into EIGHT
   legs pre-cut in the runner's own leg table (MIRI_LEGS — the
   workflow's matrix is GENERATED from it by a setup job, so a
   contributor's `--leg <slug>` and CI's parallel legs cannot
   drift), added the coverage net (a leg reaching no audited family,
   an audited family no leg reaches, or a leg carrying no families
   turns the setup job red before any toolchain download — its
   first catch: overlay::font::field_tests rode CI's pure-core leg
   while the audited list had never heard of it), and re-based the
   cap onto the owner's eight-minute law: no miri leg RUNS longer
   than eight minutes, calm or loaded; the runaway cap is twelve
   (the law plus the design's own four-minute margin). The same law's first supermassive
   catch (2026-12-22, the compactness round's continuation): the
   knee table's "7.0" line carried TWO seats — the chaos lane's
   bare-metal runner host and the e2e head guest — whose floors
   read together for one day and then parted (the runner 289/288
   keys/s on two consecutive runs, the arbiter confirming the
   drift; the guest holding 273). One pin cannot hold both
   without a widened band, and a widened band is the one move the
   table forbids, so the seats split the way the RT line already
   does: the chaos lane declares its seat
   (`ZENICTRA_KNEE_SEAT=runner-host`), the guests ride the plain
   kernel line, and the knee table carries both keys with their
   own measured pins. Instruments: `sm_storm.py`'s seat-aware
   `_kernel_line` + the split table, `supermassive.yml`'s declared
   seat, and the ledger record in `DRAIN_KNEE_LEDGER.md`.

### night-masterzen-1 (2026-12-22) — the engrave pass

The owner's engrave focus, landed move by move (no version bump, no
band widened, no kernel state grown):

1. **The description engraved end to end** — the product's one-line
   identity is now "Kernel-level Wayland-only macro engine. Pure
   eBPF input tap, synthetic input injection. Zero daemon. Boring
   and serious.", carried by ONE string through the manifest, the
   two CLI surfaces that render it, the README header, and the
   release body. Instrument: the tree-wide grep (the old wording has
   zero carriers outside the dated CHANGELOG); the `-V` render
   proof.
2. **The terminal verb retired** — `zenictra edit` and its SIGUSR2
   bell are gone; the edit mode's entries are the overlay's own
   lanes (the set-master console's menu, the ring gesture), and the
   wake pipe carries the termination family and off's bell only.
   The proof batteries re-laned onto the ring gesture — the same
   lane the owner's hand drives — with the seat pointer opened
   where the verb once made it unnecessary. Instruments: the unit
   suite (211 pins, the wake lane's negative pin included); the
   battery row ledgers (gesture/pill vocabulary, marker readers
   synced).
3. **The set-master** — the ">_-" chrome has its own name, face,
   and menu: the console paints "set" from the same glyph table a
   bubble's letter paints with, the two-pill menu reads set / save
   (the word box computed from the text), the mode banner is
   [set]/[play], and the docs speak one name from the paint to the
   ledger. Instruments: the ink pins (the strip's and each pill's
   word ink, counted at the owner's canvas); the battery's marker
   and banner rows.
4. **The current mainline witness** — the e2e kernel matrix boots
   the pinned 7.4.0 guest through the FULL battery (the owner's
   "kernel 7.5.0" ask, answered honestly: 7.5.0 does not exist —
   kernel.org's mainline IS 7.4, released 2026-12-20 — and the row
   moves when it is tagged). The two sha256 pins were verified
   byte-for-byte (local download + recompute) before landing.
   Instruments: the pin table in supermassive-e2e.yml; the compat
   ledger's row and reason.
5. **The masterclass shell** — the zylaxion CLI shape, ported: the
   brand palette on every clap-rendered surface, the UX bridge
   (brand-styled fatal errors, the case-insensitive typo rescue
   behind clap's own engine, exactly one canonical footer, exit 2),
   the single-tier help law (clap's auto dump and its `help`
   subcommand disabled — one curated reference answers `-h`,
   `--help`, AND the bare invocation: sharp one-liners, runnable
   examples, zero bloat), the doctor verb (build facts, the kernel
   station re-running the attach chain's four probes read-only from
   ONE probe source, the session station, the tap's live state,
   every verdict naming its fix, exit 1 gating scripts), and the
   did-you-mean tip on a typo'd `setup --emit` value. Instruments:
   the 16 new pins (the bridge renders, the suggestion engine's
   thresholds and ties, the reference's integration pins); the live
   proof run (the doctor's report, the caps-typo rescue, the bare
   invocation) recorded in the session.
6. **The README wears the mature reference's skeleton** — What
   zenictra IS, the never-be charter (three fence tables: no game,
   no AI/ML lane, no Claude-style telemetry or data plane, no
   phone-home, no keystroke storage, no non-Linux ever — and the
   owner's fixed cross-platform answer quoted), Requirements,
   Limitations (honest), Contributing, Security, Documentation,
   Test results, Release verification, in the reference's order.
   Instruments: the section-order sweep against the reference
   outline; codespell over the touched docs.

### night-frontier-Z11 (2026-12-22) — the mastering pass

The estate walked itself and closed what it found (no verb, no
flag, no version bump, no band widened). Three moves:

1. **The ledger's own hygiene** — the innovation ledger carried
   two copy-paste-corrupted headings (rows C and D doubled their
   own tails) and two links into audit files that do not exist in
   this tree (the night-masterzen era's audits — verified absent
   across the full 286-commit history, the repo unshallowed to the
   initial commit to check, not assumed); the links now point at
   where the laws actually live (the GLOSSARY's dropped-ledger and
   burst-capacity entries, RULES's zero-drop rows), the absence
   stated, and the Z1/Z2 audit docs' README relative path is
   fixed. Instruments: the tree-wide link checker (0 broken links,
   0 duplicated headings after).
2. **The stale-matrix sweep** — four living docs still enumerated
   the KVM matrix without the PREEMPT_RT leg Z10 row B landed that
   same day: the README's lane inventory, the FAQ's kernel-floor
   and fleet paragraphs, CREDIBILITY claim 5's instrument cell.
   All synced to the rt-6.12 pocket as RULES row 33 already
   carried it; the dated records left as history, untouched.
   Instruments: the same checker plus the enumeration sweep over
   every living doc.
3. **The first-swing record** — the e2e fleet's one red on the
   audited commit: the 6.8 leg's write band (median 51 us, max 98,
   against the band 13..33), the first observed swing of a
   quantity pinned as "never swung on any leg any round" since the
   round-17 shape. The whole window rode elevated together (press
   91 us, release 116 us, wake 65 us, decision 562 us): the
   seat-load signature, not a code move. The failed job's re-run
   on the same commit judged success — the next run's verdict is
   the arbiter — and the band stays (a pin is never widened by a
   red). The finding is recorded where the claim lives: the
   battery's provenance comment (sm_latency.py) and the latency
   ledger's 6.8 row, with the diagnostic it buys — a write red
   with the propagation medians calm is the regression shape; a
   write red with the whole window elevated is a seat-load day.
   The same day's arbitrated rounds turned the finding into the
   day's shape: the 6.6 leg's witness tax (15 us against -4..8,
   the window internally clean — the contrast load-resistant but
   not load-immune) and the 6.6 leg's write band (42 against
   16..40) bit in their turn, each arbitrated green by the next
   window, the last round quiet whole (tax 1, drift meter 0,
   stability 3) — the fleet's rolling-load day, named and recorded
   in the witness battery's provenance comment and the witness
   ledger's 6.6 row, nothing widened.
   Instruments: the rootless battery — the seven dry-run controls
   and the resource-contract selftest (every healthy case pinned,
   every control red), `build.sh check-all -q` green inside its
   2-minute budget, gate-keepers green, and the e2e re-run's
   success verdict.

Full session record:
[audit-night-frontier-Z11.md](audit-night-frontier-Z11.md).

### night-frontier-Z10, row B (2026-12-22) — the PREEMPT_RT leg

The matrix law's own deepening (no product line moved, no
verb, no flag, no version bump): "every kernel claim rides the
KVM matrix" — and the matrix had no PREEMPT_RT line, the
kernel family the nanosecond-determinism audience (industrial
control, pro-audio, robotics) actually runs. Three moves:

1. **The leg** — a seventh matrix pocket, `rt-6.12`: the
   pinned Debian trixie RT kernel
   (linux-image-6.12.117+deb13-rt-amd64-unsigned, pool-pinned
   by sha256 the same permanent-URL way the bookworm 6.1
   witness rides), carrying the FULL battery. The go/no-go
   config checks were done at pin time from the deb's own
   /boot/config: PREEMPT_RT=y, BPF_SYSCALL=y, BPF_JIT=y,
   DEBUG_INFO_BTF=y, FUNCTION_TRACER=y, DYNAMIC_FTRACE=y,
   SERIAL_8250=y, INPUT_UINPUT=m — the attach lane, the BTF
   lane, and the console lane all live on the RT kernel. The
   staging lane learns the one shape Debian carries that the
   ubuntu pockets do not: xz-compressed modules, decompressed
   at staging (the runner owns the decompression, the guest
   stays minimal).
2. **The keying, single-sourced and RT-aware** — an RT kernel
   is its OWN kernel line: the scheduler it carries changes
   the latency physics a plain line's pins must never judge,
   so the single sm_drift keying (which the drift, latency,
   storm, witness, clocksource, and daemon tables all ride —
   previously four separate copies of the same parse, now one
   source, the hygiene the row's own docstrings always
   claimed) keys the rt marker (Debian's '-rt', Ubuntu's
   'realtime') as a distinct line: 6.12.117+deb13-rt-amd64 ->
   '6.12-rt'. The existing legs' keys are unchanged (6.6, 6.8,
   7.0 — no behavior change, the batteries' own green rows the
   proof).
3. **The calibration law's own shape, stated before the first
   run** — the RT leg's first run lands RED on every
   uname-keyed forcing row (the Z5 law: an unpinned line is
   red until pinned from a measured reading — a new kernel
   line cannot land silently, witnessed live on the RT leg);
   the red rows publish the readings, and the pins are baked
   from them with their provenance in the same shape every
   Z-table before it used. A disagreeing day does not bake.

Instruments: the matrix leg and the staging lane
(supermassive-e2e.yml: the rt-6.12 pocket, the pinned deb, the
xz decompress), the single-sourced keying
(scripts/supermassive/sm_drift.py `_major_minor`, the four
former copies now importing it), the keying controls
(scripts/dev/dryrun-clocksource.py's line-parse section: the
two RT shapes keyed as their own lines, a plain line never
carrying the suffix), and the kernel-compat doc's matrix
paragraph. Full session record:
[audit-night-frontier-Z10.md](audit-night-frontier-Z10.md).

### night-frontier-Z10, row C (2026-12-22) — the clocksource witness

The metrology gap, closed: every nanosecond pin the estate
publishes — the Z6 propagation chain and its slice
decomposition, the Z7 drain floor, the Z9 witness tax — rides
the seat's clocksource, and until this row no instrument named
WHICH ruler the seat carried (tsc, hpet, kvm-clock, ...) or
measured that ruler's own floor. A seat that silently falls
back from tsc to hpet or to refined-jiffies keeps every
existing row green while every nanosecond reading changes
meaning. The instrument that guards the instruments, one row
deep (no product line moved, no verb, no flag, no version
bump):

1. **The name row** — the seat's current clocksource read from
   the kernel's own sysfs naming, pinned per kernel line as an
   ALLOWED SET (the fleet's honest rulers for that line; a set,
   not one name — a runner generation may legitimately carry
   more than one). A reading outside the set is RED: the ruler
   changed, and every pin the push published rode it, named the
   push it moved. The table ships calibration-open (the Z6
   law): the first green run's readings are the pins; an
   unpinned line while the table carries others is the forcing
   row's own red (the Z5 law).
2. **The floor row** — the ruler's empirical granularity: the
   minimal nonzero successive CLOCK_MONOTONIC delta over a
   bounded sample loop (200k reads or 0.5 s, whichever lands
   first; the zero deltas skipped by design — two reads inside
   one tick do not name the tick). clock_gettime's
   CLOCK_MONOTONIC is the userspace face of the same timekeeping
   clocksource the kernel's ktime_get stamps ride — the honest
   proxy, named. Published every push; RED above a labeled
   engineering ceiling of 100 us, the coarse-clocksource
   disaster (refined-jiffies territory, where every nanosecond
   claim on the seat is a lie).
3. **The offering row** (a note, never counted) — the
   environment's available_clocksource menu, observed.

The seat: the full lane on every leg, called BEFORE any
measurement it guards — the ruler is named first, then the
pins that ride it. Instruments: the battery
(scripts/supermassive/sm_clocksource.py, riding the supermassive
full lane), the local dry-run's controls
(scripts/dev/dryrun-clocksource.py: the changed ruler caught
RED through the real judge and through the module's own table,
the refined-jiffies floor caught RED past the ceiling while
tsc-shaped and hpet-shaped floors pass — the ceiling owns the
disaster, the name row owns hpet's honesty — and the sampler
itself run live, pure userspace, proven nonempty on a healthy
host), and the living ledger
([CLOCKSOURCE_LEDGER.md](CLOCKSOURCE_LEDGER.md)). Full session
record: [audit-night-frontier-Z10.md](audit-night-frontier-Z10.md).

### night-frontier-Z9 (2026-12-21) — the witness tax pass

The tap's passivity as physics, the estate's one licensing
claim that still rode architecture: the price the HOST'S OWN
INPUT PATH pays for the witness being attached — the fentry
dispatch and the in-kernel filter the host's write(2) on
/dev/uinput now carries on every event — measured attached
against detached, the difference is the tax. No product line
moved — a battery, a dry-run, and a living ledger only:

1. **The estimator, and the trap it escapes** (named before any
   red taught it): one press is two writes (the KEY event, then
   the SYN), both dispatched through `input_event()` — the very
   call the fentry tap hooks. w_r is the monotonic interval
   spanning the whole pair, from immediately before
   `injector.press()` to immediately after it returns. An
   interval from the KEY's wire stamp to the write's return
   CANCELS the letter write's own tap cost (the dispatch delays
   the stamp and the return equally — the filter's heaviest
   work vanishes from the difference); only the pair-spanning
   interval carries the WHOLE presence. The interpreter's path
   between the two writes is constant across states (userspace
   never feels the tap), so the A/B difference kills it by
   construction.
2. **ABBA** (the Z6 lesson made structural): attached at phases
   1 and 4, detached at 2 and 3. The row of record is the LEVEL
   CONTRAST — the mean of the two attached phase medians minus
   the mean of the two detached — which kills a LINEAR envelope
   exactly (both means sit at the window's temporal center; a
   clock slew, a thermal ramp, a load ramp cancels) and carries
   the tax whole. The far pairing (phase 1 minus phase 3) reads
   T - 2R under a linear envelope; differenced against the
   level contrast it cancels the tax exactly and reads the
   doubled drift alone (2R) — the pure drift meter, refusing
   publication past its band.
3. **The honest scoping, stated**: NO PLAYER lives in either
   state — `on` cannot run detached (the lifecycle requires the
   attach), so a player-carrying A/B is not this product's
   shape; the battery clears the lane first (an idempotent
   `off`), the consumer's wakeup cost stays the Z6 wake slice's
   territory, and the letters ride the ring's capacity by
   construction (180 per attached phase against the 2730
   arithmetic, the dropped-ledger bracket proving the delivery
   whole).
4. **The kernel-model control, the battery's own proof of
   honesty**: a synthetic window carrying a planted +40 us
   per-press tax on the attached phases, run through the REAL
   judge against a pin of 0 +- 10 — caught RED on the first
   dry-run run, while the flat model passes green; a battery
   that cannot catch a planted tax is a gimmick, and this one
   refused to be. The ABBA algebra is pinned exact to the
   microsecond (the level contrast kills a planted ramp at
   exactly 0; the far pairing reads T - 2R in every model; the
   drift meter identity level minus far = 2R holds at 12
   exactly).
5. **The stated limit** (the honesty law, before any red
   teaches it): an envelope curved like the state pattern
   itself — the quadratic family over a four-phase window — is
   indistinguishable from a tax by ANY four-phase contrast (the
   eigenmath of four points permits killing the linear or the
   quadratic leak, never both). The instrument names the shape
   it cannot kill; the stability row gates the within-phase
   envelope, the far control gates the linear drift, and a
   disagreeing day does not bake.
6. **The first live round's lesson** (the bite was the
   finding, the Z6 round-17 discipline): the shared runner read
   level -2 with far +5 — the window's tail ramped, the
   quadratic leak rode the level contrast as a negative, and
   the first shape of the crown gate went red on a healthy
   window: a sign error, not teeth. The fix: a NEGATIVE reading
   is the noise floor dominating a sub-resolution tax,
   published as the finding, never a red (the tap cannot make
   the host's path faster); the teeth stay where they really
   bite — the judge's band per kernel line (6.6 at 2, 6.8 at
   4, 7.0 at 0, each +-6, baked from the first green e2e runs
   of 2026-12-21 with the provenance in the ledger), the sanity
   ceiling, the drift row, the stability row.

Instruments: the witness battery (scripts/supermassive/
sm_witness.py, riding the supermassive full lane and every
full-battery KVM leg), the local dry-run's controls
(scripts/dev/dryrun-witness.py), and the living ledger
([WITNESS_TAX_LEDGER.md](WITNESS_TAX_LEDGER.md)). Full session
record: [audit-night-frontier-Z9.md](audit-night-frontier-Z9.md).

### night-frontier-Z10, row A (2026-12-22) — the daemon comparison, measured

The EBPF_ONLY_VS_DAEMON doc's comparative half, made countable
(the Z3 pattern — a claim that rode architecture — applied to
the doc a license buyer reads beside the pricing table). No
product line moved, no verb, no flag, no version bump: a
battery, a staging lane, a dry-run, and a living ledger only.

1. **The witness** — ydotoold from ydotool v1.0.4, the daemon
   shape the distros ship today (the last upstream release,
   the revision Debian and Ubuntu package). The SOURCE is the
   pin (tarball sha256 verified in the staging lane, the
   supply-chain law's own pattern); the binary is derived per
   lane inside the pinned ubuntu:24.04 container, C99 + libc
   only, staged into the full-battery guests' rootfs beside
   the payload. The estate's own code never imports, links,
   or vendors it — the battery spawns it as its measured
   subject and reaps it in its own teardown.
2. **The daemon's idle census** (the window: 1 s settle, 10 s
   measured, spawned as the session user) — the residency the
   shape must hold to exist: one live process; one control
   socket counted in the kernel's OWN /proc/net/unix table (a
   bound socket is in the kernel's table, a stale file is
   not); the held-fd surface, each fd categorized (socket, the
   uinput device, anon inodes — an fd outside the pinned
   categories is the artifact's surface GROWING, red the push
   it lands); VmRSS and the fd count pinned per kernel line
   with bands; the CPU ticks and context-switch deltas
   published as observed notes only (the seat's scheduler,
   not the artifact's contract — the 'on' row's poll-cadence
   discipline).
3. **The estate's census, the same window** — the process
   table and the kernel's unix table scanned: 0 zenictra
   processes, 0 zenictra sockets, every push, measured — while
   attached the estate's residency is the pinned kernel
   objects (the Z9 witness tax's own domain), zero userspace,
   always.
4. **The contrast row** — both sides restated as one quotable
   fact on every full-battery leg's ledger: the daemon-shape
   holds 1 process, 1 live socket, N fds, R kB RSS to exist
   between keystrokes; the estate holds 0, 0, 0, 0 — both
   measured on the same kernel line and the same push.
5. **The honest scoping, stated** — one pinned daemon shape at
   idle, not a claim about all daemons; idle IS the comparison
   (the daemon exists to exist between keystrokes; the
   estate's claim is nonexistence between keystrokes); the
   runner lane carries the named note, never a verdict (the
   comparison's seats are the pinned kernel legs).

Instruments: the daemon comparison battery
(scripts/supermassive/sm_daemoncompare.py, riding the
supermassive full lane after the allowlist — the estate's
lifecycle fully down, the honest off-state), the staging lane
(supermassive-e2e.yml's payload job: the pinned tarball, the
container build, the artifact round-trip into the rootfs), the
local dry-run's controls
(scripts/dev/dryrun-daemoncompare.py: the planted backdoor fd
caught by the category judge, the RSS and fd drifts and the
forcing row caught RED, the /proc parsers pinned — the dry-run
caught its own author once: the stat parse first read
stime/cutime instead of utime/stime, the control did exactly
what a control is for — and the unix-table census counting
both the daemon's live socket and a planted zenictra socket),
and the living ledger
([DAEMON_SHAPE_LEDGER.md](DAEMON_SHAPE_LEDGER.md)). Full
session record: [audit-night-frontier-Z10.md](audit-night-frontier-Z10.md).

### night-frontier-Z10, row D (2026-12-22) — the straight-line body, machine-checked

The Z1 claim's own upgrade, one row deep (no product line
moved, no verb, no flag, no version bump): "a straight-line
body the verifier admits (no loops to walk), so the per-event
work is bounded by a body that cannot walk" was COUNTED — the
62 xlated instructions — but a count is not a shape, and the
verifier admits bounded loops since v5.3, so "cannot walk" is
a property of THIS body, not of eBPF. The row proves it
structurally, from the dump the budget row already holds (no
second program is ever loaded, no tool spawned):

1. **The edges** — every explicit control edge the dump prints
   (goto/call pc+N) lands in-bounds and points FORWARD: a
   back-edge is a cycle the verifier must walk, and the day
   one lands, the counted ceiling stops being a bound — red.
2. **The shape** — the dump's numbering dense from 0 and
   parsing to exactly the counted length (a desync refuses
   judgment), at least one exit present, and nothing
   orphaned: reachability walks the explicit edges plus the
   REAL fall-throughs (adjacency breaks at exit and at the
   unconditional ja — eBPF's own semantics, not an
   approximation), so a region no path enters is dead code,
   red.
3. **The healthy note** publishes the shape (instruction
   count, forward-edge count, exit count) so the ledger
   between pushes is a one-line diff; a structure change is
   red the push it lands.

Instruments: the tap battery's CFG rows (sm_tap.py
`_cfg_rows`, riding the budget row's own dump in the
supermassive full lane), the local dry-run's controls
(scripts/dev/dryrun-cfg.py: the back-edge, the out-of-bounds
jump, the dead region behind an exit, the no-exit body, the
parse desync, and the numbering gap all caught RED by the
real judge; the healthy conditional-skip shape green). Full
session record: [audit-night-frontier-Z10.md](audit-night-frontier-Z10.md).

### night-frontier-Z9, row B (2026-12-22) — the ledger watches its own attach point

The out-hunt's sharpest hygiene find, one row deep (no product
line moved, no verb, no flag, no version bump): the drift
ledger's watch set named the admission cost's birthplace
(`kernel/bpf/verifier.c`) and the stamp's birthplace
(`drivers/input/evdev.c`) but not the fentry target's own house
— `input_event()` is defined and exported in
`drivers/input/input.c` (verified in the v6.8 and v7.0 trees
through the contents API), and that file's drift is the one
that can break the attach itself. The tool's default watch set
grows one row; the living ledger rebuilt with the API's own
answers — `input.c` took 2 commits across v6.6...v6.8 and 26
across v6.8...v7.0, none touching the target's own signature —
and the rebuild re-validated the evdev row (0 and 8, exact)
while catching a transcription typo in it (the alloc_flex sha
is 323bbfcf1ef8; the API answers 422 for the misquoted
623bbfcf1ef8). The row-B prediction itself was tested and
named: "near zero like evdev.c" held for the first window (2)
and failed the second (26) — the refusal is recorded, and the
refined standing prediction lives in the doc.

Full session record: [audit-night-frontier-Z9.md](audit-night-frontier-Z9.md).

### night-frontier-Z8 (2026-12-21) — the setup ledger: `zenictra setup`, the recipe printed, never applied

The owner's opsec call, landed as a verb: the canonical udev rule
and the three systemd units ride the binary itself
(`include_str!` — the repo's bytes ARE the ledger's bytes, and
the four files join the package include list so a registry
tarball carries them too), printed with their blake3
fingerprints and the copy-paste commands. The binary stays a
reader — it never writes /etc, never runs sudo, never enables a
unit, never touches the uinput ACL — a contract of five
never-does lines pinned by tests so a write path breaks the
contract's own test first:

1. **The full ledger** — the read-only kernel quartet + the
   uinput capability probe + each file's path, blake3, and
   content verbatim + the command block + the verification
   hints + the contract.
2. **`--check`** — honest verdicts (`OK` / `MISSING` / `STALE` /
   `DENIED` / `INCONCLUSIVE`), exit 0 only when every row is
   OK; a file that exists but is not the canonical bytes is
   STALE, the drift named, never assumed fine.
3. **`--emit <section>`** — one canonical file verbatim
   (pipe-clean for `| sudo tee <path>`), or the unit set
   separator-prefixed; the packager lane.
4. **`--json`** — the same verdicts machine-readable, the four
   blake3s and every probe row.
5. **The capability probe is the honest one** — the uinput row
   tries the OPEN (the exact capability `on` needs) and names
   its refusal: DENIED when the uaccess grant has not landed or
   no local seat holds it, MISSING when the node is absent.

Instruments: the verb (`src/commands/setup.rs`), the pure-law
suite (`test/setup_tests.rs` — the content judgement, the
fingerprint shape, the JSON escaping, the refusal vocabulary,
the never-does contract), and the four Cargo.toml include
entries. Full session record:
[audit-night-frontier-Z8.md](audit-night-frontier-Z8.md).

### night-frontier-Z7 (2026-12-21) — the drain knee pass

The reliability lane's one empty promise closed: the sustained
half of the zero-drop law was an honest sentence with no number
("a rate past the consumer's drain is honest backpressure") —
now the consumer's own drain rate is a pinned, fail-able
quantity per kernel line. No product line moved — battery rows,
a dry-run, and a living ledger only:

1. **The drain floor, measured live** (every full leg) — the
   storm's own letter stream carries the measurement: the
   whole-window rate at which the player's letters arrive IS
   the sustained drain (the storm's pacing keeps the ring
   saturated, so the arrivals pace at the consumer's own
   per-record cost — the 40 ms inline hold plus the seat's
   rendering overhead). The mechanism is read from the
   player's own loop: every tap-mode keydown runs a whole
   touch lifecycle inline, so the floor is a design constant
   wearing the environment's clothes — ~25 keys/s expected on
   the runner, ~16 on the guests.
2. **The pin table, the Z5/Z6 keying** — uname-keyed per kernel
   line, a floor with a band; calibration-open by law (the
   first green run's readings are the pins), the forcing red
   for an unpinned line, and a drift below the band red the
   push it moves: a slowed consumer is named in the ledger
   before a user meets it.
3. **The paced ladder** (every full leg, the same player
   window) — three sustained rounds at 40/80/160 keys/s, rates
   that bracket the known seat drains, the dropped ledger
   bracketed flat through all of them (the ladder's demand
   sits under the ring's capacity by construction, so a growth
   in the ledger is the drain collapsing mid-ladder — the
   knee's own red), every letter observed inside a window
   sized to the slowest honest seat.
4. **The honest bounds, stated** — the floor is a floor, not a
   ceiling (a seat that keeps pace reads the injector's own
   pacing, named as a bound); the post-injection tail is
   published where a backlog phase exists and refused where
   the drain kept pace; the retired "sustained half" NOTE is
   replaced by the rows that give it a number.

Instruments: the storm battery's knee rows
(scripts/supermassive/sm_storm.py), the local dry-run's
controls (scripts/dev/dryrun-storm.py), and the living ledger
([DRAIN_KNEE_LEDGER.md](DRAIN_KNEE_LEDGER.md)). Full session
record: [audit-night-frontier-Z7.md](audit-night-frontier-Z7.md).

### night-frontier-Z6 (2026-12-21) — the latency physics pass

The owner approved the depth consultation's chosen row: the
propagation chain between the two endpoints the estate's rows
already measured, decomposed into fail-able per-kernel-line
instruments. No product line moved — a battery, a dry-run, and
a living ledger only:

1. **The kernel-stamped propagation** (every seat) — the press
   chain from the input core's own stamp on the injected
   keydown (the moment `input_event()` ran — the very call the
   fentry tap hooks) to its own stamp on the touchscreen's down
   frame: one clock, both ends, no tracer in the pinned window.
   The release half rides the same arithmetic on a hold bubble's
   keyup-to-lift. Pinned per kernel line, the Z5 table shape.
2. **The decomposition** (every seat, the straced twin window) —
   the wake slice (the kernel's half), the decision slice (the
   player's userspace work, a same-log difference), the write
   cost (the kernel's own measured duration), and the deliver
   slice — each an independently measured difference of
   independently measured moments, each pinned per kernel line,
   each red the push it drifts.
3. **The two witnesses that license the arithmetic** — the
   domain witness (every keyboard stamp inside the battery's
   own monotonic bracket: the empirical proof the input core
   stamps ride the monotonic clock, red the day a kernel line
   changes it) and the closure row (the two independently
   sampled bridge offsets' agreement inside a labeled 250 us
   engineering band — the fail-able form of the chain's sum).
4. **The refusal the battery is proudest of, stated**: the
   naive sum identity is ALGEBRAICALLY TAUTOLOGICAL (the middle
   segments telescope; any pairing closes to zero by
   construction) — an instrument that cannot fail is theater,
   and it is refused the way the loom lane was refused. The
   tracer's own cost is the A/B observation, published never
   pinned; the compositor's wake pattern stays the Z2 note it
   always was; the coalescing shape is observed only.
5. **The pin table ships calibration-open by law** (the RRC
   discipline): the first green run's logged readings — the
   day's readings line, one greppable line per leg — are the
   pins, baked with their provenance; from that push an
   unpinned line is red as its own forcing row.

Instruments: the latency battery
(scripts/supermassive/sm_latency.py, riding the supermassive
full lane on the runner and every full-battery KVM leg), the
local dry-run's 33 controls (scripts/dev/dryrun-latency.py),
and the living ledger
([LATENCY_PHYSICS_LEDGER.md](LATENCY_PHYSICS_LEDGER.md)). Full
session record:
[audit-night-frontier-Z6.md](audit-night-frontier-Z6.md).

### night-frontier-Z5 (2026-12-21) — the verifier-drift pass

The sharp skill's first row: the Z2 drift signal made FAIL-able,
and the kernel-side history behind it quoted for real. No
product line moved — instruments and a living doc only:

1. **The drift battery** (every full leg) — the Z2 row published
   the admission cost per kernel leg but its one fail line (the
   labeled band of 1000) was an engineering ceiling far too wide
   to name the drift it published: a bump that moved 65 to 70
   between pushes, or a new LTS landing unpinned, rode green.
   The Z5 battery (scripts/supermassive/sm_drift.py) turns the
   signal into a table: a uname-keyed pin per kernel LINE (7.0
   at 65, 6.6 at 70, 6.8 at 70 — the Z2 day-one readings, each
   with its provenance), a tight band of +-4 around each pin,
   drift between pushes RED the push it moves, and an UNPINNED
   kernel line RED as its own forcing row — a new LTS cannot
   land silently; the table refuses the run until the line is
   pinned from a measured green run. The reading rides the Z2
   instrument's own lane (BPF_OBJ_GET the pin, fdinfo, fd
   closed); the tap battery keeps its contract row, this adds
   the per-kernel table over the same pin — no second program
   is ever loaded.
2. **The kernel-side ledger** (a living doc) — the upstream
   history of the files whose behavior the signal rides, built
   by a dev tool (scripts/dev/build_drift_ledger.py) that
   enumerates the commits between line tags through GitHub's
   commits-with-path listing and quotes only what the API
   returned. The day-one findings, all real: `verifier.c`
   absorbed 119 commits across v6.6...v6.8 (the whole
   state-pruning and scalar-spill family the admission cost
   rides) and 476 across v6.8...v7.0, while `evdev.c` absorbed
   ZERO and 8 — the input path did not move between these
   lines, and the drift's home is the verifier. The honest
   instrument story is in the doc: the compare API refused the
   whole-cycle range with its documented 404, so the listing
   became the instrument, named so nobody re-derives it. (Row B
   of Z9, 2026-12-22, added the third file the watch set should
   have carried from day one — `input.c`, the fentry target's
   own source: the API answered 2 and 26 across the two windows,
   none touching the target's signature, and the rebuild
   re-quoted the evdev row, catching a transcription typo in it
   — the alloc_flex sha is 323bbfcf1ef8, not the quoted
   623bbfcf1ef8.)
3. **The living doc** (docs/VERIFIER_DRIFT_LEDGER.md) — the
   measured table with provenance per pin, the quoted upstream
   history, the standing testable prediction (a new line's cost
   for this image moves only with verifier-side walk changes;
   the input side stays at its stable floor), and the rebuild
   commands.

Full session record:
[audit-night-frontier-Z5.md](audit-night-frontier-Z5.md).

### night-frontier-Z4 (2026-12-21) — the crash-physics pass

The owner approved the vault's two depth rows: the torn-save
impossibility made empirical, and the whole-binary syscall
allowlist. Both landed with instruments that can fail; none
grows the CLI surface, the kernel state, or the version:

1. **The torn-save impossibility, storm-proven** (every seat)
   — the atomic-save law (night-masterzen-4: O_EXCL create,
   write, fsync on the same handle, rename) was reasoning until
   now; the crash battery (scripts/supermassive/sm_crash.py)
   turns it into physics. Each cycle plants a valid OLD config
   (the player loads it through its own parser at spawn), drives
   the product's own edit verb (`zenictra edit`, the SIGUSR2
   bell), drags the 'w' bubble to a new home through the seat's
   virtual pointer (press, walk, release — the exact gesture the
   owner's hand makes; the release drops the carry and the
   loop-top persist_drops runs Config::save with the NEW bytes),
   and SIGKILLs the player at a randomized offset inside that
   drag-and-save window. The judge is the law itself: the config
   on disk must equal the OLD bytes or the NEW bytes — a splice,
   a truncation, a garbage tail, or a missing file is a red row
   with the cycle and the bytes named. The judge's every failure
   shape is dry-run locally (old/new/splice/truncate/garbage/
   missing), and the stranded-temp census rides its own row
   (a crashed save MAY strand its temp; the law promises the
   config, not the temp's corpse — and the census is published
   so a leak the product ever grows is named in the numbers).
   What it does NOT prove, stated: the fsync's power-loss domain
   (a host power cut behind the page cache is the hardware's
   contract; the law pinned here is the crash window, which is
   what a SIGKILL is).
2. **The whole-binary syscall allowlist** (every seat) — the
   economy pinned K = 3 per touch (Z2); the allowlist battery
   (scripts/supermassive/sm_allowlist.py) pins the CLOSED SET of
   syscall NAMES each lifecycle verb may spend — attach, on, off,
   detach — under an UNFILTERED stock strace (the closed set is
   the point: a filtered trace could never see a smuggled name).
   The pin is honestly split, the sm_economy discipline: the
   pinned core (the product's own contract — bpf for the loader's
   lane, the pin plane's file vocabulary, the config's atomic
   save, the signal bell, the exit lane) is red on drift; the
   environment-open categories (the allocator/loader terrain,
   the futex park lane, the socket family) ride observed NOTE
   rows — the category is the contract, the exact subset is the
   seat's. A name outside both — a smuggled inotify_add_watch, a
   surprise io_uring_setup — is red the push it lands: the LTS
   drift signal at the whole-binary level, a signal no
   competitor publishes. The 'on' row pins the LIFTOFF window
   (spawn to gate-on), honestly named: the parked loop's poll
   cadence is the compositor's wake pattern, not this row's
   contract. The parser and classifier are dry-run locally
   (pid-prefixed lines, resumed continuations, signal markers,
   ENOSYS entries, red/note/spent classification).

Honest limits, stated in the audit record: the allowlist's
pinned core was derived from the product's source contract and
calibrated against the first live runs — a first-push red that
names a missing-but-legitimate core name is the open loop doing
its job, fixed by pinning the name only if the source contract
justifies it, never by closing the row. Full session record:
[audit-night-frontier-Z4.md](audit-night-frontier-Z4.md).

### night-frontier-Z3 (2026-12-20) — the environment-survival pass

The owner approved the out-hunt's finding: the README's licensing
claim "hotplug-safe and suspend-safe" rode architectural
reasoning with no instrument behind it — the one claim in the
tree that violated the estate's own no-claims-without-proof law,
sitting in the section a license buyer reads first. Both words
now carry instruments that can fail, riding the existing
supermassive lanes with no new verb, no new flag, no new kernel
state, no version bump:

1. **The input churn rows** (every seat: the runner lane and
   every full-battery KVM leg) — a second keyboard plugs in,
   types, and unplugs in rounds around the tap, and one keyboard
   is destroyed mid-press (the yanked-dongle shape: a keydown
   whose release never exists). The rows pin, empirically: the
   surviving keyboard's letter arrives after every churn round,
   the churn's own letter is counted in the reader (the whole
   story, both directions — the ring is FIFO, the count is the
   witness), the destroyed keyboard's press arrived exactly once
   with its missing release changing nothing, and the dropped
   ledger brackets the whole churn at zero. The tap's
   ahead-of-every-device posture (fentry on input_event itself)
   stops being an argument and becomes a measured fact.
   Instruments: the survival battery
   (scripts/supermassive/sm_survival.py, hotplug_battery), riding
   the runner lane and the KVM guests' rootfs.
2. **The suspend row** (the KVM legs only, the ZENMASS_SUSPEND
   gate) — one REAL ACPI S3 suspend-to-memory with an RTC alarm
   wake, performed by the guest itself on the q35 machine the e2e
   lane boots: the init arms the flag only after the kernel's own
   power surface proves out (the mem state listed AND an RTC wake
   alarm present), the battery arms the alarm, writes
   /sys/power/state, and the write blocks through the freeze —
   the monotonic clock's jump is the sleep's own proof (a no-op
   write returns instantly with the clock standing; the
   classifier refuses it). Across the freeze rides a HELD touch
   (the hold row's own planted config), and after the thaw four
   claims pin: the pin plane's object ids are the SAME objects
   (map_id/prog_id read from the pins' own fdinfo through
   bpf(BPF_OBJ_GET) — the sm_tap verifier row's own lane; a
   re-created object would carry a new id and the row names it),
   the delivery survives (a post-thaw letter arrives — the ring
   buffer's wakeup and the player's loop both carried), the held
   touch lifts on the wire (the post-thaw keyup's BTN_TOUCH 0
   edge, read raw from the touchscreen's evdev node — no stuck
   finger survives the resume), and the dropped ledger never
   grew. The runner lane never suspends a hypervisor it does not
   own: the row rides a named NOTE there (printed, never
   counted), and the guest legs carry the verdicts.
   Instruments: the survival battery (suspend_battery), the
   guest's S3 gate (scripts/ci/zenictra-init.sh arm_suspend_row),
   and the local dry-run's controls
   (scripts/dev/dryrun-survival.py: the S3 classifier over a fake
   sysfs tree — thawed, absent, refused-with-reason, the no-op
   write caught — plus the dropped row's three arithmetic checks and
   the id-drift comparison).

Honest limits, stated in the audit record: the row proves the
GUEST's S3 path (the kernel's own suspend/resume under the tap),
not physical-hardware firmware; and it proves the tap and the
player survive, not the compositor's internal resume state
machine. Full session record:
[audit-night-frontier-Z3.md](audit-night-frontier-Z3.md).

### night-frontier-Z2 (2026-12-21) — the countable-precision pass

The owner approved the vault's two remaining deferred moves; both
landed with instruments that can fail, riding the existing
supermassive lanes (the runner lane and the KVM legs) with no new
verb, no new flag, no new kernel state, no version bump:

1. **The syscall economy contract** — the exact syscall count per
   COMPLETE touch lifecycle (press to ABS_MT frames to lift),
   pinned by the stock strace: every touch costs exactly K = 3
   syscalls — two write(2) calls on the touchscreen (one whole
   down frame, 144 bytes, six 24-byte events; one whole lift
   frame, 96 bytes, four events) and one clock_nanosleep (the
   40 ms hold) — and NOTHING else: no per-touch ioctl, no read on
   the device, no third write. The count is not an average and not
   a band: 5 typed keys must produce exactly 10 writes and 5
   sleeps, every run, every kernel. The counting window rides the
   trace itself ([after UI_DEV_CREATE on the touchscreen fd .. the
   last lift-frame write], so setup and teardown never pollute
   it), and the loop's own bookkeeping (the poll wakes and the bpf
   book lookups — the delivery, not the touch) rides an observed
   NOTE row, honestly not pinned: the compositor's wake pattern is
   not this estate's contract. Instruments: the syscall economy
   battery (`scripts/supermassive/sm_economy.py`, its own player
   spawn under the stock tracer), staged by the runner lane and
   the KVM guest's rootfs.
2. **The verifier-contract row on the KVM legs** — the kernel's own
   admission cost for the loaded program, pinned per push per
   kernel leg: verified_insns, the verifier's own
   processed-instruction count, read from the pinned program's own
   fdinfo — the battery holds the pin's fd itself through the
   kernel's bpf(BPF_OBJ_GET) syscall ABI (a pinned program cannot
   be open(2)ed — the pin's fops answer -EIO — and no stock tool
   prints the field yet, so the kernel's own syscall surface IS the
   instrument; the field itself is v5.16's, commit aba64c7da983 —
   every floor-leg kernel carries it). The row pins: the
   tracing-family type, the id cross-checked against the bpftool
   budget row's own program, the admission cost nonzero and at
   least the whole final image (the verifier never admits an image
   it never walked), and inside a LABELED engineering band (1000
   processed instructions for a straight line whose xlated image is
   62 — a labeled band, stated as one, never a law), with the fd
   closed the moment the read is done (the leave-no-residue law).
   The published number is the LTS-drift signal: an LTS bump that
   silently changes the admission cost is named on every push before
   a user meets it. Instruments: the tap battery's verifier rows
   (sm_tap.py), riding the same typing window as the Z1 budget
   rows. The first measured readings (the drift signal's day-one
   baseline, straight off the green runs' logs): the economy row
   pins K = 3 identically on every seat (the runner's
   7.0.0-1018-aws, the 6.6.162 floor leg, the 6.8.0-155 noble leg,
   the 7.0.0-44 head leg — "5 touches typed cost exactly 10 writes
   and 5 clock_nanosleep"), and the admission cost reads 65 on
   the 7.0 kernels (runner and head leg) against 70 on the 6.6
   and 6.8 LTS legs — the per-kernel verifier difference the row
   exists to publish, visible on day one.

Full session record:
[audit-night-frontier-Z2.md](audit-night-frontier-Z2.md).

### night-frontier-Z1 (2026-12-20) — the proof-depth pass

The owner approved three deepening moves; all three landed with
instruments that can fail:

1. **The zero-drop law as arithmetic, not observation** — the 500-key
   storm's zero-drop outcome was an empirical surprise; it is now a
   derived consequence. The ring's capacity is computed from
   single-sourced constants (65536 bytes of ring data, 16-byte
   records on an 8-byte kernel header — a 24-byte stride, 2730 whole
   records in flight), and every demand under that capacity is
   lossless by construction, however instantaneously it arrives.
   Instruments: `src/ebpf/ring.rs` (the shared constants, included
   `#[path]` by the ebpf crate — the `filter.rs` discipline), the
   Kani ring-capacity family (the floor law proven over its two
   orthogonal whole-space windows — every ring size at the shipped
   record shape, and every record shape at the shipped ring — plus
   the shipped 2730 cell and the record ABI), the unit suite's cells,
   and the storm battery's construction row, which re-derives the
   capacity from the source literals and asserts the storm's whole
   demand (1000 records, even as one instantaneous burst) rides under
   it with 1730 records of margin.
   The sustained half stays honest: a rate past the consumer's drain
   is the kernel's own backpressure — counted in the dropped ledger,
   healed by the anti-tornado resync, never a silent loss.
2. **The per-event kernel budget, counted and measured** — the tap's
   fentry body is a straight line the verifier admits (no loops to
   walk), so per-event work is bounded by a body that cannot walk.
   The battery reads the loaded program's xlated instruction count
   through the stock bpftool (named, never wrapped) and the kernel's
   own run-time accounting (`bpf_stats_enabled`, armed for the
   typing window and restored after — the leave-no-residue law holds
   for sysctls too), and asserts the measured average rides under
   the counted ceiling with the margin labeled conservative — an
   engineering margin, stated as one, never sold as a law.
   Instruments: the tap battery's budget rows in the supermassive
   full lane (runner, arm64, and the KVM legs alike).
3. **The touch wire machine-checked** — the MT protocol B laws the
   proof battery pins byte-for-byte are now proven with the shapes
   the solver can walk honestly: the tracking-id wheel stays in its
   band over its whole REACHABLE state space (the local verifier
   caught the first shape quantifying outside the function's real
   contract on the negative flank — a genuine catch, fixed with the
   precondition stated); BTN_TOUCH is exactly the empty-screen edge
   over the whole count space; the down/up/lift-all frame laws ride
   concrete cells (the corpus discipline — a heap-Vec walk under ANY
   symbolic input outmeasures the twelve-minute cap: measured twice
   on CI, and once locally at 11m40s for a single symbolic bool)
   with the domain-ceiling length at 26 and the unit suite
   byte-pinning the full frames; and the books law rides an
   induction step — one arbitrary state, one arbitrary legal
   action, the invariant preserved — which owns every interleaving
   of every length. All fourteen of the new harnesses PROVED
   locally (1m57s) on the installed verifier before the push. Instruments: the Kani lane's
   `touch-frame-laws` and `touch-books-law` families
   (.github/workflows/kani.yml), plus the unit suite's cells.

Full session record:
[audit-night-frontier-Z1.md](audit-night-frontier-Z1.md).

### Earlier depth moves (recorded where they landed)

- The nanosecond verdict (the resource contract's latency discipline)
  — [audit-night-masterclass-elegance-1.md](audit-night-masterclass-elegance-1.md).
- The proven-laws lane itself (Kani over the pure laws: floor, parse,
  domain, drift, glyph) —
  [audit-night-independent-3.md](audit-night-independent-3.md).
- The counted-drop ledger and the anti-tornado resync (the
  night-masterzen era — its audit files are not part of this
  tree; the laws carry the record here) —
  [GLOSSARY.md](GLOSSARY.md)'s dropped-ledger and burst-capacity
  entries, and [RULES.md](RULES.md)'s zero-drop rows.
- The reproducible build, the KVM kernel matrix, the cross-arch
  battery, the evidence freeze — see [NOTES.md](NOTES.md)'s record
  chain.

## Deferred (awaiting the owner's word — not yet approved)

- **The paint cost model as arithmetic** (night-frontier-Z15, scoped
  and deferred with its reason): the A/B bench's ms/frame
  (1.54 -> 2.72 for the crystal cut) is a sandbox reading, not a
  law. The law the menu named — `bytes_touched = f(scene state)`,
  coefficients pinned per canvas, the measured frame held under the
  model plus a margin — was scoped against the painters and found
  to need two instruments this move did not land. (1) The cost unit
  that IS additive is the VISITED pixel: every painter is a box
  walk (`for py in y0..y1 { for px in x0..x1 { ... } }`) whose
  bounds are arithmetic in the painters, so `visits = sum of box
  areas per pass` is exact and additive — but counting it needs
  either a pure box-extent function shared with every painter or a
  counter behind `cfg(test)`; the WRITTEN pixel count, which a
  sentinel render can measure with no product intrusion, is a
  UNION (the rings overlap the body, the glyph sits inside it) and
  cannot be summed from per-bubble coefficients. (2) The time half
  — ns per visited pixel — is a seat property: pinning it needs a
  calibration lane on the KVM matrix like the latency pins, and a
  pin baked from one host's reading would be a false red on every
  other seat. A census without the time law is a counted quantity
  with its instrument missing; landing it alone would be scope
  growth, not a law. The shape, if ever built: a pure
  `paint_visits(scene)` shared with the painters' box arithmetic,
  the visited count pinned exactly by a test, the ns-per-visit
  coefficient calibration-open per seat (the forcing row on a new
  seat, the Z6 law), and the frame judged from BOTH sides (under
  the model plus its margin, above the model's floor — the ring
  capacity law's shape, for render).
- **The tap's own pointer sight** (night-cybergym-12, awaiting the
  owner's word): Wayland cannot show a client the pointer outside
  its input region — there is no passive pointer sight in the
  protocol. The eBPF tap sits at `input_event()` and sees every
  input event from every device; a pointer-sample lane in the tap
  (a second ring record carrying absolute coordinates) would give
  the pointer-driven ambient modes a whole-output sight with no
  stolen clicks and no replay latency. Deferred because it widens
  the tap's observation domain — a privacy-posture decision the
  owner alone makes — and the modes it would sharpen are cosmetic.
  The shape, if ever built: a separate ring buffer, paint-only
  consumers, the same zero-drop ledger law every tap lane rides.

## Refused for good (the never-list — do not research here)

Each refusal below is a standing law with its seat named in
[RULES.md](RULES.md); re-proposing any of them is re-litigating a
settled decision without a new instrument:

- **Telemetry or accumulation of any kind** — the M2 side-channel
  law: no keystroke distribution, no per-pin listing, no uptime
  window, no dump wrapper. The control map and the ring buffer are
  the ONLY kernel state.
- **A second input path** — no kprobe shadow, no fallback lane, no
  compatibility shim behind a feature flag. One path, done
  perfectly, or a named refusal.
- **New CLI surface of any kind** — no new verb, subcommand, or
  flag; deepening rides inside the existing five verbs (the
  minor-bump-only law; a major bump is the owner's decision alone).
- **The serde family, X11, a daemon, sockets, watchdogs, storage
  beyond the config file, device grabs, `/dev/input` access, udev
  rules, motion on the touch wire** — the estate laws, each with its
  gate.
- **Loom-based concurrency proofs** — the concurrency surface is the
  player's poll loop plus the kernel's ring buffer; there is no
  hand-rolled lock-free algorithm in this tree to model-check, so a
  loom dependency would prove the vendors' internals, not this
  tree's code — theater, not proof (the kani.yml header's own
  verdict, kept here so the answer survives).

## The bar a new depth move must clear

1. It deepens what exists (no surface growth of any kind).
2. It carries an instrument that can fail, and the instrument rides
   a CI lane that runs it on every push.
3. Its claims name their scopes: what is proven whole-space, what is
   a labeled engineering margin, what stays empirical and why.
4. It syncs RULES.md, CREDIBILITY.md, the CHANGELOG, and this ledger
   in the same commit it lands in — a depth move without its record
   is a rumor, not an asset.
