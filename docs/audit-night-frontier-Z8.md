<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-frontier-Z8 — the setup ledger: `zenictra setup`, the recipe printed, never applied

Task: the owner's opsec call — instead of warning users about the
udev rule and the systemd units and leaving them to hunt the wiki,
and instead of an installer that writes /etc, the binary GROWS A
VERB that prints the whole recipe: the canonical files with their
fingerprints, the copy-paste commands, and an honest verifier.
The binary stays a reader; every mutation a machine ever receives
is a keystroke its owner chose.

## The design (the consultation's, landed)

`zenictra setup` is a LEDGER, not an installer. Four surfaces, one
truth:

- **The full ledger** (`zenictra setup`): the read-only kernel
  probes (the same quartet `attach` pre-flights and `status`
  reports — release + the 6.6 floor, lockdown, bpffs, BTF — plus
  the uinput capability), then each canonical file's path, blake3,
  and content verbatim, the copy-paste command block, the
  verification hints, and the never-does contract.
- **`--check`**: only the probes, each verdict its own word —
  `OK` / `MISSING` / `STALE` / `DENIED` / `INCONCLUSIVE` — and
  exit 0 only when every row is OK. Scriptable, fail-loud, never a
  silent fallback verdict. A file that exists but is not the
  canonical bytes is `STALE` — the drift is named, never assumed
  fine.
- **`--emit <section>`**: one canonical file verbatim (udev,
  attach, handover-path, handover-service), or the unit set
  separator-prefixed (systemd, all) — print-only, so the packager
  redirects it into place: `zenictra setup --emit udev | sudo tee
  /etc/udev/rules.d/60-zenictra-uinput.rules`.
- **`--json`**: the same verdicts, machine-readable — the four
  files' blake3 fingerprints, then every probe row by name,
  verdict, and note.

## The single-source law, carried to the system files

The four canonical files ride the binary itself:
`include_str!` embeds `scripts/package/60-zenictra-uinput.rules`
and the three `assets/` units at compile time, and those four
entries join Cargo.toml's package include list so a registry
tarball carries the exact bytes too. There is no second copy to
drift: the bytes in the repo ARE the bytes the ledger prints,
hashes, emits, and checks — a moved file is a compile error, a
renamed target breaks the tests first.

## The capability probe (the honest one)

The uinput row does not parse `getfacl` text: it tries to OPEN
`/dev/uinput` for writing — the exact capability `on` needs — and
names its refusal: `DENIED` when the uaccess grant has not landed
or no local seat holds it (an SSH session never gets the ACL —
the designed failure the udev rule's own comment promises), and
`MISSING` when the node does not exist. The units' enabled state
comes from `systemctl is-enabled`'s own exit code, `INCONCLUSIVE`
when systemctl is absent — non-systemd hosts are named, never
guessed.

## The read-only contract, pinned by tests

The five never-does lines — no /etc writes, no sudo subprocesses,
no unit enablement, no uinput ACL edits, no udev reloads — are a
const array the tests pin, so a setup command that ever grows a
write path breaks the contract's own test first. The vocabulary
(`Section::from_flag`'s six names, the verdict words, the four
target paths) is pinned the same way, and the test suite is
`test/setup_tests.rs` — the pure laws (the content judgement, the
fingerprint shape, the JSON escaping, the refusal vocabulary)
without a filesystem.

## Honest limits, stated

- The ledger's kernel probes are the same read-only quartet as
  `status`; setup does not re-probe anything a boot-time attach
  would learn later (bpffs may mount after setup runs — the row
  says what is true NOW).
- `--check`'s file rows compare whole bytes; an edited-but-
  equivalent rule (a comment difference) is honestly STALE — the
  user decides, the binary never assumes.
- The exit-code surface is 0/1 for check/json, 2 for an unknown
  `--emit` section — the flag's vocabulary is named in the
  refusal.

## The landing

One verb, one command module (`src/commands/setup.rs`), one test
suite, the Cargo.toml include entries, and the docs (README's CLI
section, the INNOVATIONS row, the CREDIBILITY claim, this
record). No product line moved, no version bump. The same push
carries the Z6 one-line finding the ninth round named (the hold
round's lift stamp: the wait was there, the frames were landing,
the extraction was missing — the round's own stamps printed
`lift 0` three times and the fix is the one assignment).
