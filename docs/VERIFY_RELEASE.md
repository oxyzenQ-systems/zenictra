<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# Verifying Release Artifacts

Every zenictra release ships one archive with two companions — its
SHA-256 sidecar and its GPG detached signature — plus a GitHub
artifact attestation over the archive. The trust chain is short and
entirely external to the binary:

    owner-signed GPG release tag (the owner's primary key)
        |
    v
    release workflow verifies the tag signature and its commit
        |
    v
    pinned toolchain, locked dependencies, the project's gates
        |
    v
    release build  ->  <archive>.sha256sum over the final archive
        |               <archive>.asc (GPG, the dedicated release-signing subkey)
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

Three files publish together for every release, and all three are
required:

| File | What it is |
| --- | --- |
| `zenictra-v<VERSION>-linux-amd64-v3-musl.tar.gz` | the release archive |
| `zenictra-v<VERSION>-linux-amd64-v3-musl.tar.gz.sha256sum` | the archive's SHA-256 and its basename, written by coreutils' `sha256sum` over the final archive |
| `zenictra-v<VERSION>-linux-amd64-v3-musl.tar.gz.asc` | a GPG detached ASCII-armored signature over that same archive, made by the owner's dedicated release-signing subkey |

The artifact attestation is not a download: it is a signed provenance
record GitHub stores for the archive and for its checksum sidecar,
bound to this repository and to `.github/workflows/release.yml`.

SHA-256 is the project's single digest; earlier releases carried
three checksum lanes per archive (SHA-512, BLAKE3, SHAKE256), retired
since night-critical-estate-2, and their sidecars remain valid for
the files they shipped with. The archive signature is mandatory: the
release workflow fails when the signing key is missing, does not
match its pinned fingerprint, or cannot sign — there is no
unsigned release.

## Verify the GPG signature

The archive is signed with the maintainer's dedicated release-signing
subkey (SIGN-CI), under the same primary key as the release tag. The
identities are pinned in this repository:

- primary key fingerprint: `42A3798A67CAA831A6B3A9269877FF11433117A3`
- release-signing subkey: `04A4E2E83F008DB5EDD3E3C8FE651912005874A7`
  (ed25519, sign-only)
- public key: `assets/gpg/maintainer-9877FF11433117A3.asc`

Import the public key from this repository and verify the signature
against the archive it names:

    gpg --import assets/gpg/maintainer-9877FF11433117A3.asc
    gpg --verify zenictra-v<VERSION>-linux-amd64-v3-musl.tar.gz.asc \
        zenictra-v<VERSION>-linux-amd64-v3-musl.tar.gz

The output must report a good signature and name the SIGN-CI subkey
`04A4E2E83F008DB5EDD3E3C8FE651912005874A7` as the signing key (the
primary fingerprint shown is `42A3 798A 67CA A831 A6B3  A926 9877
FF11 4331 17A3`). A signature naming anything else is not this
project's signature — report it. The release workflow verifies every
`.asc` the same way, with this public key, before anything uploads.

## Verify the checksum

    sha256sum --check zenictra-v<VERSION>-linux-amd64-v3-musl.tar.gz.sha256sum

The sidecar names the archive by its basename, so run it in the
directory that holds both files. A mismatch means the archive is not
the one the release workflow hashed.

## Verify the provenance (recommended, beside the signature)

The checksum proves the bytes match what the workflow recorded. The
attestation proves **which workflow, on which commit, in which
repository** produced the record — and GitHub signs that record with
a short-lived certificate bound to the workflow run. It complements
the GPG signature; it does not replace it. Verify the archive with
the GitHub CLI:

    gh attestation verify ./zenictra-v<VERSION>-linux-amd64-v3-musl.tar.gz \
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
point at the commit it is building. The owner's primary private key
is never in CI: the tag is cut at the owner's console. The one key
the workflow holds is the dedicated release-signing subkey, in an
isolated keyring inside the build job alone, to sign the archive
(the "Verify the GPG signature" section above). You can perform the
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

renders the build identity card: the version and description, one
blank line, then the build label (`pro-<platform>` on a release
download, `local-...` on a self-built binary), the commit, the build
time, the compiler (the rustc that built the binary; the eBPF Rust
toolchain and the bpf-linker that built the embedded object), the
owner, the publisher, the license, the source URL, and the **SHA-256
of the running executable**, computed when you ask — ending with the
`Copyright:` row, the absolute last line:

    ./zenictra sig

renders the compact integrity report, one row per fact:

    [D0] Owner Mark:     EMBEDDED  (.oxyzenQ.owner, record v1, trailing SHA-256 agrees)
    [D1] Owner:          rezky_nightky (oxyzenQ)
    [D2] Binary SHA-256: <the digest of this exact binary>
    [D3] eBPF-object-integrity  PASS — zenictra-tap SHA-256 <the object's digest>

[D3] reads PASS when the embedded object's bytes, re-hashed in
process, equal the digest the build stamped over them; a mismatched
or unstamped object renders FAIL and the exit is 1. A non-eBPF
project renders `[D3] skip non-ebpf-project from estate oQs`
instead — zenictra always embeds its object. The report carries the
exact `gpg --verify`, `sha256sum --check` and `gh attestation verify`
commands for this release and the host's attest-log summary. It
exits 0 when the mark is intact and D3 passes, and 1 otherwise.

Two honest limits:

- The embedded mark is **attribution**. It names the owner; it cannot
  prove who built the file, because anyone who can edit the binary
  can rebuild the record. Authenticity comes from the checks above.
- The digest `-V` prints is a **fingerprint**: compare it with
  `sha256sum zenictra` over the file you extracted from a verified
  archive — the two must match (the release lane asserts this on
  every shipped binary). A binary cannot contain the hash of itself,
  so this line is never a self-check.
- The D3 row is the same kind of fact one level down: the embedded
  eBPF object's SHA-256 against the digest the build stamped for it.
  It catches a damaged or swapped object; the stamp rides in the
  same binary, so it is no proof against a capable editor — the
  signature and the attestation are.

You can also inspect the owner mark without running the binary, with
standard tooling only:

    readelf -S -W zenictra | grep oxyzenq
    objcopy --dump-section .oxyzenQ.owner=mark.bin zenictra /dev/null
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
