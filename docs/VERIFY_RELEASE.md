<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# Verifying Release Artifacts

Every zenictra release ships **three** checksum files per archive,
covering classical + post-quantum algorithms — and, when the owner's
signing key is configured for the release lane, a GPG detached
ASCII-armored signature (`.asc`) per archive. Verify at least one
checksum before trusting a downloaded binary; verify the signature
when it is present.

## Artifacts

One archive ships — the x86-64-v3 tier is the only one the release
matrix compiles (the v3-only shipping contract, night-independent-4).
The tarball name carries the platform tier the build matrix compiled:

    zenictra-v<VERSION>-linux-amd64-v3-musl.tar.gz

The binary inside is **fully static** (`static-pie` musl: no dynamic
loader, no glibc version floor — zenictra is pure Rust, so the whole
musl runtime is baked into the file). It runs on any Linux
distribution with an x86-64-v3 CPU, no distribution package is a
prerequisite. Verify the static posture yourself after unpacking:

    readelf -l zenictra | grep INTERP || echo "static — no dynamic loader"
    readelf -d zenictra | grep NEEDED || echo "static — names no shared library"

(Both must print nothing — the ABI truth; `ldd`'s refusal text varies
with the binary shape, static-pie prints "statically linked", so the
readelf pair is the stable instrument.)

Each archive is the flat invariant the release lane asserts before it
ships: the binary, the LICENSE, and the README.md, at archive root —
nothing else. Since night-cybermaster-6 the lane also packs every
member root:root BY NUMBER and refuses the lane on any other owner
(read it back with `tar --numeric-owner -tvf <archive>`): an
extraction as root keeps the archive's owner, and an archive owned by
the CI runner's uid would hand the binary to whichever local user
happens to carry that uid. The v80.0.0-beta.1 archive predates that
tripwire and carries the runner's uid (1001/1001); v80.0.0-rc.1 is
the first release to ship the tripwire — verified by hand at
release time: the published archive's checksum lane reads OK and
every member extracts as 0/0. The instrument travels across the
owner's repository family, and the family's state as of
2027-01-01 is on record: this lane is the only one packing by
number — the sibling Rust release lanes still bake the runner's
uid (1001/1001) into their archives, and their own verify pages
make no tripwire claim, so no claim is broken; the hardening has
not spread yet.

| Companion file | Algorithm | Notes |
| --- | --- | --- |
| `.tar.gz.sha512sum` | SHA-512 | the classical checksum (`sha512sum -c`) |
| `.tar.gz.b3sum` | BLAKE3-256 | the fast hash (`b3sum -c`) |
| `.tar.gz.shake256` | SHAKE256-512 | the quantum-resistant digest (python3, below) |
| `.tar.gz.asc` | GPG detached signature | present when the signing secrets are configured; its absence is the documented checksums-only shape, never a silent gap |

## Verify a checksum

    sha512sum -c zenictra-v<VERSION>-linux-amd64-v3-musl.tar.gz.sha512sum

or, for BLAKE3:

    b3sum -c zenictra-v<VERSION>-linux-amd64-v3-musl.tar.gz.b3sum

or, for SHAKE256 (the digest is 64 bytes, 128 hex characters):

    python3 -c "import hashlib; d=open('zenictra-v<VERSION>-linux-amd64-v3-musl.tar.gz','rb').read(); print(hashlib.shake_256(d).hexdigest(64))"

and compare the output against the `.shake256` file's first field.

## Verify the GPG signature

The release signs with the maintainer's SIGN-CI subkey. The identity
is pinned in two places in this tree — `assets/gpg/pinned-maintainer-fpr.txt`
(the primary fingerprint) and the pinned value inside the release
lane itself:

- primary key fingerprint: `42A3798A67CAA831A6B3A9269877FF11433117A3`
- SIGN-CI signing subkey: `04A4E2E83F008DB5EDD3E3C8FE651912005874A7`
  (ed25519, sign-only, expires 2029-12-05)

Import the public key from this repository (the same bytes the release
lane trusts) and verify:

    gpg --import assets/gpg/maintainer-9877FF11433117A3.asc
    gpg --verify zenictra-v<VERSION>-linux-amd64-v3-musl.tar.gz.asc \
        zenictra-v<VERSION>-linux-amd64-v3-musl.tar.gz

The verify output must name the pinned SIGN-CI subkey
(`04A4E2E83F008DB5EDD3E3C8FE651912005874A7`) as the signature key. A
signature naming anything else is not this project's signature —
report it.

## Verify the binary's own signature surface

The artifact carries its own provenance (night-signature-advanced-1,
the family's masked depth matrix): the ownership claim rides masked
u64 words in the binary — no printable ASCII run of four or more
bytes exists in either masked layer, so a `strings`/`rg` sweep has
no claim wording to strip (the public Copyright and Source credit
lines ride plain by the sibling's precedent, `src/cli.rs`) — and
materializes only on the version-report surface. Two commands, both offline:

    ./zenictra -V

renders the full report: the build label (`pro-<platform>` on a
release download, `local-...` on a self-built binary), the build
time, the materialized `Signature:` line, the `Depth-matrix:` line
(`fp=` fingerprint, `status=verified`, the `b3:` anchor, the storage
layers), the copyright, the license, and the source URL. A pristine
build reports `status=verified`; `status=tampered` means the masked
layers no longer recompute their own fingerprints and anchor — do
not trust the binary.

    ./zenictra sig

renders the six-depth ladder over the artifact's own provenance:

    D0 runtime-identity   the materialized manifest's identity claim
    D1 embedded-marker    the masked authors layer binds to it
    D2 anchor-integrity   the blake3 anchor recomputes from the bytes
    D3 binary-self-hash   the running image's own blake3 fingerprint
                          (recompute it yourself over the extracted
                          file — `b3sum zenictra` — and compare; the
                          release `.b3sum` digest covers the ARCHIVE,
                          a different byte stream, so the two never
                          match — and it is a fingerprint, never a
                          self-verifying seal)
    D4 tap-object         the embedded eBPF object re-hashes to the
                          build-time stamp
    D5 commit-signature   the build's verified verdict over the
                          commit the binary was built from

The verdict classes, exactly as the family renders them:

- `SIGNATURE: AUTHENTIC (6/6 depths verified)` — every depth verified,
  including the maintainer-signed commit; exit 0.
- `SIGNATURE: UNSIGNED (5/6 depths verified)` — every integrity depth
  (D0-D4) verified, and the provenance chain stops at an unbound
  commit: a missing GPG signature is a missing provenance link, not a
  modification (exit 1). A build from a commit the maintainer signed
  reads AUTHENTIC; check D5's own row for the exact state.
- `SIGNATURE: TAMPERED (D<n> <depth> — <reason>)` — an integrity depth
  refused, a foreign signer, or a failed cryptographic check (exit
  1). Do not trust the binary; report it.

The release lane runs both surfaces on every artifact it ships: the
`-V` identity greps and the sig verdict gate live in
`.github/workflows/release.yml`'s verify step — the published bytes
are the bytes whose ladder CI watched render.

## Reproducible rebuild

The published bytes are the bytes an independent host rebuilds from
source. The recipe is committed in the tree:

    scripts/release/repro-build.sh

On any Linux host with the repo's pinned toolchain (run
`./scripts/dev/bootstrap-ebpf.sh` once first), a clean checkout of the
release tag, and network access for the lockfile-resolved crates:

    git checkout v<VERSION>
    ./scripts/release/repro-build.sh
    sha256sum reproducible-zenictra

That hash must equal the hash of the `zenictra` binary inside the
release tarball (the recipe carries the release matrix's own flag
string, including the redacted path prefixes). The CI lane
`oQs Guard - Reproducible Release Chain` runs the same recipe on
two independent runner hosts per push and `cmp`s the binaries
byte-for-byte — the standing proof the recipe is deterministic.

## The registry surface

The `zenictra` crate on crates.io rides the same tag law: the publish
lane runs after the tagged commit's CI board is fully green, the
package size gate measured the real tarball against the crates.io
upload cap, and a re-pushed tag is an honest no-op (the registry
already holding the version ends the lane without a second upload).

### The sig verdict contract for this channel

A registry build reports what the registry can prove, and the honest
answer is the fail-closed one: `cargo install zenictra` then
`zenictra sig` answers **TAMPERED, exit 1 — by design, never a
defect** (verified live from a `cargo package` extract with no
`.git`, the registry's own physics). D0-D4 all pass: the masked
identity layers, the anchor, the self-hash, and the tap-object stamp
are embedded in the binary and carry their own evidence — nothing
rides beside it, so unlike the sibling's proof-pack lane nothing is
missing here. D5 refuses by name: "built from a source snapshot
without VCS evidence - the commit signature cannot be verified
here". A crates.io source tarball carries no `.git` directory, so
the commit-signature binding has nothing to verify at build time;
the build stamps that state and the row refuses it. The verdict law
stays fail-closed: the registry build is never diluted into an
"unverified" tier, and the report itself names the exact missing
evidence. The `-V` surface stays honest the same way: the masked layers still
read `status=verified`, and since night-cyberblade-1 the Build line
names the release commit — `local-linux-amd64-gnu (<short id>)` —
recovered from the authored provenance carrier
`assets/release-commit.txt` the publish lane writes and the include
allowlist ships (this repository's sha256 object format blocks
cargo's native `.cargo_vcs_info.json` embedding; the lane's gate is
`scripts/gates/check-package-vcs.py`, and the live registry-lane
simulation is recorded in
[audit-night-cyberblade-1.md](audit-night-cyberblade-1.md)).
`unknown` survives only from a source snapshot without the carrier
— the absent commit named, never guessed.

The full verdict ladder, for contrast: the 6/6 AUTHENTIC lane is the
maintainer-signed build (a git checkout whose HEAD carries the
pinned maintainer key's signature, verified at build time in an
isolated keyring); the 5/6 UNSIGNED lane is a real-commit build
whose HEAD carries no GPG signature — a missing provenance link,
not a modification; the registry's no-VCS refusal is tampering-class
(there is no commit to bind, only a snapshot to trust blind), so it
reads TAMPERED and names D5. One contract, three honest states; the
source is the truth (`src/ebpf/attest/mod.rs` is the policy the row
renders).

## The rule of the lane

What the lane cannot prove, it says: the checksums-only shape (no
`.asc` files) means the signing secrets are not configured for the
repository — the release is still shippable, and the checksum verdict
stands on its own. No claim in the release body outruns the files
that ship beside it.

Since night-cybermaster-3 the release page carries no authored
claim at all: it is GitHub's own default — the tag as the title and
GitHub's generated notes as the body. This document is where the
verify recipe lives, and the CHANGELOG carries the dated notes.
