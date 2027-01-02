<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-critical-estate-2 — the provenance redesign (2027-01-02)

The owner's ask: audit the tree against the oQs engineering
standard for release identity — embedded owner identity, externally
verified release provenance, SHA-256 standardized — keep what is
at its peak, replace what is a gimmick, prove every change on the
real artifact, and never over-engineer. The standard's own words
carry the verdict criterion: simple by design, owner identity
embedded, provenance externally verified, SHA-256 standardized,
boring and serious.

## 0. How the audit was run

The tree is heavy (506 tracked files, about 33k lines of Rust under
`src/` and `ebpf/`, about 22k under `test/` and `fuzz/`), so the
reading was surgical: every file touching identity, digests,
signatures, or the release lane was located by pattern and then read
at its call site. Each inventory row below names the file and states
whether the finding was CONFIRMED by running something or INFERRED
by reading. The baseline was recorded on the pristine tree before
any change: the full `cargo test --locked` suite, the wholesale gate
sweep, and the commit-trailer hook proven live in a disposable clone
(section 1).

## 1. The commit-trailer gate — proven, not assumed

The owner's law: no commit on `main` carries a tool vendor's
attribution trailer. The sandbox side was audited first: the `git`
binary is the real executable (no wrapper), there is no
`/etc/gitconfig`, no template hook, no `commit.template`, and no
`trailer.*` configuration — the sandbox injects nothing; a vendor
trailer can only arrive if an agent types it. The repository's own
refusal was then proven live, in a throwaway clone under `/tmp`
(never pushed): `scripts/gates/check-commit-trailers.sh --self-test`
passes its ten-row fixture matrix, a real `git commit` whose message
carries `Co-Authored-By: Z CLI <noreply@z.ai>` is refused by the
`commit-msg` shim (exit 1, the commit never forms, the clone's
commit count unchanged), and the owner's shape lands byte-for-byte
with exactly two trailers. CONFIRMED.

## 2. Inventory — the identity machinery as it stood

| Component | Where | What it did | Verdict |
| --- | --- | --- | --- |
| D0 runtime identity | `src/info/signature.rs`, `src/cli/mod.rs` | the ownership claim as XOR-masked u64 words, materialized on `-V` as `Signature: Pure eBPF builtin — Official Build by ...` | replace: masking is string obfuscation, and "Official Build" is a trust verdict shown merely because identity exists |
| D1 embedded marker | `src/info/signature.rs` | a second masked layer (the authors string) bound to the first by a prefix check | replace: not a structured binary marker, survives nothing a `strings` sweep cannot find once materialized |
| D2 fingerprints | `src/info/signature.rs` | FNV-1a 64 digests over the clear bytes, const-evaluated, recomputed at runtime | remove: a non-cryptographic custom fingerprint system |
| D3 anchor | `src/info/signature.rs`, `scripts/release/generate-provenance-words.py` | a BLAKE3 digest over the framed clear payload, mirrored by a 464-line pure-Python BLAKE3 | remove: custom cryptography maintained on two sides |
| build-side BLAKE3 | `build/blake3.rs` (512 lines) | a hand-written BLAKE3 so the build script could stamp without dependencies | remove |
| D4 tap-object seal | `build/tapstamp.rs`, `src/ebpf/attest/mod.rs`, `src/ebpf/loader.rs` | a BLAKE3 stamp over the staged eBPF object; the loader refuses to attach when the embedded bytes do not re-hash to it | remove the runtime gate: the stamp is a plain hex string in the same binary, so the attacker the gate names patches both in one pass; the real parity proof stays in CI (`check-prebuilt-parity.sh`) |
| D5 commit signature | `build/gpg.rs`, `src/ebpf/attest/mod.rs` | the build runs `gpg` against HEAD in a throwaway keyring and stamps the verdict; `sig` refuses on it | remove: the owner's signature belongs to the release tag, verified in the trusted release pipeline, never an engine inside the product |
| `sig` verdict ladder | `src/commands/sig.rs`, `sig_report.rs` | six rows, AUTHENTIC / UNSIGNED / TAMPERED, exit 1 on anything but 6/6 | replace: a registry install read TAMPERED by design; the new surface states facts and never a self-issued authenticity verdict |
| attestation log | `src/ebpf/attest/log.rs` | a local append-only record of each attach, sealed into a BLAKE3 hash chain | keep the record, drop the chain: the proof-seat harness (`sm_drift.py`) reads the kernel's admission seal from the record; the chain itself detects nothing a privileged editor cannot rebuild, as its own doc states |
| lockfile fingerprint | `build/stamp.rs` | an FNV-1a 64 over `Cargo.lock`, stamped as `ZENICTRA_LOCK_HASH` | remove: no runtime consumer exists |
| release checksums | `.github/workflows/release.yml` | three digests per archive (SHA-512, BLAKE3, SHAKE256) | replace with `SHA256SUMS` |
| release tag gate | `.github/workflows/release.yml` | the tag's textual shape only | add GPG signature verification against the pinned maintainer key and the tag-to-commit binding |
| CI artifact signing | `.github/workflows/release.yml` | the SIGN-CI subkey imported from a secret and used to sign archives | remove: the owner's private key material never belongs in CI; the signed tag authorizes the source, the attestation authorizes the artifact |
| artifact attestation | — | none | add GitHub Artifact Attestation over the final archive and the checksum manifest |
| evidence manifests | `IP-EVIDENCE/manifests/` | three manifests (BLAKE3SUMS, SHA512SUMS, SHAKE256-512SUMS) | replace with one `SHA256SUMS` |
| asset sidecars | `assets/signature.{b3sum,sha512sum,shake256}` | three digest sidecars over the images and GPG trust anchors | replace with one `assets/SHA256SUMS` |
| prebuilt lane | `ebpf-prebuilt/manifest.toml`, `scripts/dev/regenerate-ebpf-prebuilt.sh`, `scripts/gates/check-prebuilt-parity.sh`, `scripts/dev/bootstrap-ebpf.sh` | BLAKE3 pins for the staged object and the `ebpf/` tree; a pinned `b3sum` binary installed everywhere | migrate to SHA-256 (coreutils), schema 3 |
| in-tree SHA-256 | `src/settings/settings_hash.rs` | a hand-rolled FIPS 180-4 core for the settings seal | delegate to the `sha2` crate: one standard implementation in the tree |
| reproducibility | `scripts/release/repro-build.sh`, `.github/workflows/reproducible.yml` | two-host byte comparison under `sha256sum` | at peak: already SHA-256, untouched |
| maintainer identity | `assets/gpg/maintainer-9877FF11433117A3.asc`, `assets/gpg/pinned-maintainer-fpr.txt` | the owner's public key and primary fingerprint `42A3798A67CAA831A6B3A9269877FF11433117A3` | at peak: the release tag gate consumes exactly these |

## 3. The target architecture

### D0 — runtime owner identity

`-V` renders plain metadata: version, description, build label,
commit, author, publisher, license, copyright, the canonical source
URL, and the SHA-256 of the running executable. The digest is
computed only when the version or signature surface is requested,
never on a normal invocation. No line reads "Official Build" or
"AUTHENTIC": the identity is attribution, not a verdict.

### D1 — the embedded owner mark

One structured record in an allocated ELF section named
`.oxyzenq.owner`: a 16-byte header (magic, version, flags, body
length, digest algorithm), length-prefixed UTF-8 fields (project,
version, author, publisher, source, license, copyright, build label,
commit, target), and a trailing SHA-256 over everything before it.
The record is written by `build.rs` from one canonical source —
`src/info/identity.rs`, compiled by both the build script and the
crate, with the package facts read from `Cargo.toml` through
cargo's own `CARGO_PKG_*` environment — so no identity string is
maintained twice. The section is allocated program data, so
`strip`, LTO, and release packaging cannot drop it; standard
tooling inspects it (`readelf -S -W`, `readelf -x .oxyzenq.owner`,
`objcopy --dump-section`). A same-length in-place edit of any
field breaks the trailing digest, which is the honest extent of the
resistance: a capable modifier can rebuild the record, and the
external attestation is what distinguishes the published artifact.

### `sig` — an identity and integrity display

`sig` reports the owner mark's state (embedded, digest consistent),
the identity fields, the commit, the target, the binary's SHA-256,
and the exact `gh attestation verify` command for this repository.
It exits 0 when the record is intact and 1 when the record is
absent or its digest disagrees — a fact about the binary, never a
claim that the binary is authentic.

### External provenance

The trust chain is the standard's: an owner-signed GPG tag, verified
in the release workflow against the pinned fingerprint and bound to
the commit being built; the pinned toolchain and locked
dependencies; the release build; `SHA256SUMS` over the final
archive; a GitHub Artifact Attestation over the archive and the
manifest; and the published release. Consumers verify with the
GitHub CLI. The CI-side GPG signing step is removed with the
secret it consumed; the owner's key never enters CI.

## 4. What is deliberately not changed

The eBPF object's bytes, the `ebpf/` tree, every domain test, the
verifier and instruction-budget gates, the reproducible-build
recipe, the Bitcoin-anchored `BRAND_ORIGIN.md` and its sidecar, the
dated audit records, and the changelog history. Git history, tags,
and the repository's SHA-256 object format are untouched.

## 5. Validation record

Each row states what was actually run, and on what. The series is
commits `00e196a` through the docs sweep; the baseline before it was
561 tests passed, the check-all gate green under its cap, and the
wholesale gate sweep green.

| Area | Result | Evidence |
| --- | --- | --- |
| Project tests preserved | PASS | 549 passed, 0 failed, 10 ignored after the cutover (the retired ladder's and chain's pins left with their code; 19 identity, codec, mark and digest pins, and the log's v3 pins, replaced them); every domain suite untouched |
| Quality gates | PASS | `build.sh check-all -q` exit 0 under the two-minute cap; `gate-keepers.sh` all sections green on every commit of the series |
| D0 metadata | PASS | `-V` on the release-shaped musl artifact renders the identity lines from the single source; the line-contract tests pin order and wording |
| D1 in the stripped, LTO'd artifact | PASS | `readelf -S -W` lists `.oxyzenq.owner` in the read-only load segment; the section survives a further `strip --strip-all` |
| Standard tooling reads D1 | PASS | `objcopy --dump-section` plus `scripts/release/inspect-owner-mark.py` decode all ten fields and recompute the digest; `readelf -x` shows the documented layout |
| Runtime digest is real | PASS | the `Binary SHA-256` the binary prints equals `sha256sum` of the same file; the release lane asserts it |
| Signed-tag gate | PASS (local) | the workflow step's script, run verbatim in a disposable clone with a throwaway key: the signed annotated tag passes; lightweight, unsigned, foreign-signed, mispointed, and wrong-primary tags each fail by name. A first run exposed a real defect (the gpg status prefix), fixed and re-proven |
| Evidence and asset manifests | PASS | `sha256sum -c` over both; the evidence gate's three mutations (corrupt digest, deleted row, edited byte) each fail by name |
| Prebuilt parity under SHA-256 | PASS | the manifest's pins cross-checked against the shell recipe; a flipped object byte and a tree edit each fail the gate |
| Commit-trailer law | PASS | section 1 |
| `gh attestation verify` against a published artifact | BLOCKED | needs an owner-signed release tag and a run of the release workflow on GitHub; the owner cuts the tag. The action is pinned to a full commit SHA, the workflow lints clean, and the lane verifies its own attestation before publishing |
| The `GPG_SUBKEY_SEC` / `GPG_SUBKEY_PW` repository secrets | OWNER-CONTROLLED | unused since this series; revoking them is the owner's decision |
| Release on a real tag | OWNER-CONTROLLED | no tag was cut and no version was bumped, by the owner's law |

## 6. The A/B measurement

The release-shaped musl artifact before (the parent commit of this
series) and after (the cutover), each the minimum of thirty runs on
the same host:

| Measure | Before | After |
| --- | --- | --- |
| binary size | 2,377,528 bytes | 2,324,360 bytes (minus 53,168) |
| a normal invocation (`--help`) | 1 ms | 1 ms |
| the version request (`-V`) | 1 ms | 2 ms |
| the identity report (`sig`) | 2 ms | 2 ms |
| `.oxyzenq.owner` in the artifact | absent | one section, read-only |
| crates in the resolve graph | 57 | 60 |

The reading: a normal invocation pays nothing for the digest (the
on-request law holds on the clock), the version request pays about a
millisecond for hashing its own image — the cost of a digest that is
computed rather than stamped — and the binary is smaller, because the
masked layers, the hand-written BLAKE3, the GPG engine and the
ladder's rendering outweigh the standard sha2 crate and its five
small companions.
