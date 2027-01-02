<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# Verifying Release Artifacts

Every zenictra release ships one archive, one checksum manifest
(`SHA256SUMS`), and a GitHub artifact attestation over both. The
trust chain is short and entirely external to the binary:

    owner-signed GPG release tag
        |
    v
    release workflow verifies the tag signature and its commit
        |
    v
    pinned toolchain, locked dependencies, the project's gates
        |
    v
    release build  ->  SHA256SUMS over the final archive
        |
    v
    GitHub artifact attestation (actions/attest, OIDC-bound)
        |
    v
    published release

This page is the consumer's half: what to download, what to run,
and what each check does and does not prove. The maintainer's half
(cutting the signed tag) lives in [MAINTENANCE.md](MAINTENANCE.md).

## Artifacts

One archive ships — the x86-64-v3 tier is the only one the release
matrix compiles (the v3-only shipping contract). The tarball name
carries the platform tier:

    zenictra-v<VERSION>-linux-amd64-v3-musl.tar.gz

The binary inside is **fully static** (`static-pie` musl: no dynamic
loader, no glibc version floor — zenictra is pure Rust, so the whole
musl runtime is baked into the file). It runs on any Linux
distribution with an x86-64-v3 CPU. Verify the static posture
yourself after unpacking:

    readelf -l zenictra | grep INTERP || echo "static — no dynamic loader"
    readelf -d zenictra | grep NEEDED || echo "static — names no shared library"

(Both must print nothing — the ABI truth; `ldd`'s refusal text varies
with the binary shape, so the readelf pair is the stable instrument.)

Each archive is the flat invariant the release lane asserts before it
ships: the binary, the LICENSE, and the README.md, at archive root,
every member owned root:root by number (`tar --numeric-owner -tvf
<archive>` reads it back) — nothing else.

| Companion file | What it is |
| --- | --- |
| `SHA256SUMS` | the archive's SHA-256, written by coreutils' `sha256sum` over the final archive |
| artifact attestation | not a download: a signed provenance record GitHub stores for the archive and for `SHA256SUMS`, bound to this repository and to `.github/workflows/release.yml` |

SHA-256 is the project's single digest. Earlier releases carried
three checksum lanes per archive (SHA-512, BLAKE3, SHAKE256) and a
GPG-signed tarball cut by a key held in CI; both are retired since
night-critical-estate-2 — the same bytes verified three ways proved
nothing once, and the owner's private key never belongs in CI. The
historical sidecars on those releases remain valid for the files
they shipped with.

## Verify a checksum

    sha256sum -c SHA256SUMS

The manifest names the archive by its file name, so run it in the
directory that holds both files. A mismatch means the archive is
not the one the release workflow hashed.

## Verify the provenance (recommended)

The checksum proves the bytes match what the workflow recorded. The
attestation proves **which workflow, on which commit, in which
repository** produced the record — and GitHub signs that record with
a short-lived certificate bound to the workflow run. Verify both the
archive and the manifest with the GitHub CLI:

    gh attestation verify ./zenictra-v<VERSION>-linux-amd64-v3-musl.tar.gz \
      --repo oxyzenQ-systems/zenictra \
      --signer-workflow .github/workflows/release.yml
    gh attestation verify ./SHA256SUMS \
      --repo oxyzenQ-systems/zenictra \
      --signer-workflow .github/workflows/release.yml

What each flag pins:

- `--repo oxyzenQ-systems/zenictra` — the attestation must come from
  this repository. An attestation minted anywhere else fails by name.
- `--signer-workflow .github/workflows/release.yml` — the attestation
  must have been minted by the release workflow, the only workflow
  that holds the attestation permission. The release workflow itself
  verifies the owner's signed tag before it builds, so a verified
  attestation also means: the source was a commit the owner tagged
  with their pinned GPG key.
- The artifact digest — `gh` hashes the file you point it at and
  requires the attestation to name exactly that SHA-256.

The verification needs the GitHub CLI (`gh`) and network access to
GitHub; it is an online check against GitHub's attestation store. The
checksum verification above is offline and independent of GitHub —
run both when you can, and treat a downloaded binary that passes
neither as untrusted.

### The owner's key

The release tag is signed with the maintainer's key, whose primary
fingerprint is pinned in this repository:

- primary key fingerprint: `42A3798A67CAA831A6B3A9269877FF11433117A3`
- public key: `assets/gpg/maintainer-9877FF11433117A3.asc`
- fingerprint file: `assets/gpg/pinned-maintainer-fpr.txt`

The release workflow imports that public key into an isolated
keyring, requires the tag to be an annotated tag whose OpenPGP
signature verifies (`GOODSIG` and `VALIDSIG` in gpg's status
protocol) under that primary fingerprint, and requires the tag to
point at the commit it is building. The owner's private key is never
in CI: the tag is cut at the owner's console. You can perform the
same check yourself against a checkout of the release tag:

    gpg --import assets/gpg/maintainer-9877FF11433117A3.asc
    git tag -v v<VERSION>

A `Good signature` line whose primary key fingerprint is the pinned
one is the owner's release authorization.

## The binary's own identity surfaces

The artifact carries its owner's identity embedded, and it states
plain facts about itself — it never certifies itself. Two commands,
both offline:

    ./zenictra -V

renders the version, the build label (`pro-<platform>` on a release
download, `local-...` on a self-built binary), the commit, the build
time, the author, the publisher, the license, the copyright, the
source URL, and the **SHA-256 of the running executable**, computed
when you ask:

    ./zenictra sig

renders the embedded owner mark's state (`EMBEDDED` when the record
in the ELF section `.oxyzenq.owner` decodes and its trailing digest
agrees), the identity fields it carries, the same executable digest,
and the exact `gh attestation verify` command for this release. It
exits 0 when the mark is intact and 1 when it is not.

Two honest limits:

- The embedded mark is **attribution**. It names the owner; it cannot
  prove who built the file, because anyone who can edit the binary
  can rebuild the record. Authenticity comes from the checks above.
- The digest `-V` prints is a **fingerprint**: compare it with
  `sha256sum zenictra` over the file you extracted from a verified
  archive — the two must match (the release lane asserts this on
  every shipped binary). A binary cannot contain the hash of itself,
  so this line is never a self-check.

You can also inspect the owner mark without running the binary, with
standard tooling only:

    readelf -S -W zenictra | grep oxyzenq
    objcopy --dump-section .oxyzenq.owner=mark.bin zenictra /dev/null
    python3 scripts/release/inspect-owner-mark.py mark.bin

The reader decodes the record (project, version, author, publisher,
repository, license, copyright, build, commit, target) and
recomputes its trailing SHA-256.

## Which builds are official releases

- The archive on the GitHub release page, verified as above: an
  **official release**.
- `cargo install zenictra` (the crates.io registry): a **local
  build**. The registry builds the executable on your machine from
  the published source; it is not the published artifact and carries
  no artifact attestation. Its `-V` says `local-...`, its `sig` says
  the mark is `EMBEDDED` (the record is as intact as a release
  build's), and that is the whole truth about it.
- A build from a source checkout: a **local build**, the same way.
- The self-built binary reproduces the release bytes bit for bit
  when built with the recipe below — that is a property you can
  check, not a claim the binary makes about itself.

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
release tarball (and the `Binary SHA-256` line its `-V` prints). The
CI lane `oQs Guard - Reproducible Release Chain` runs the same recipe
on two independent runner hosts per push and `cmp`s the binaries
byte-for-byte — the standing proof the recipe is deterministic.

## The registry surface

The `zenictra` crate on crates.io rides the same tag law: the publish
lane runs after the tagged commit's CI board is fully green, the
package size gate measured the real tarball against the crates.io
upload cap, and a re-pushed tag is an honest no-op (the registry
already holding the version ends the lane without a second upload).
A registry build embeds the maintainer-built eBPF object whose
manifest pins the exact `ebpf/` tree it was built from, and the
parity gate proves on every push that the staged object equals the
source build.
