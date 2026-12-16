<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# Contributor License Agreement (CLA)

Thank you for your interest in contributing to **zenictra**, maintained
by **rezky_nightky (oxyzenQ)** ("the Owner").

By submitting a pull request, patch, issue comment containing code, or
any other contribution (collectively, a "Contribution") to this
repository, you agree to the following terms.

## 1. Grant of Rights

You grant the Owner a **perpetual, worldwide, non-exclusive,
royalty-free, irrevocable** license to:

- Use, reproduce, modify, and distribute your Contribution.
- **Relicense your Contribution under any license**, including but not
  limited to AGPL-3.0-only, commercial licenses, or any future license
  the Owner chooses.

This grant is necessary because zenictra is dual-licensed
(AGPL-3.0-only + Commercial). Without it, the Owner cannot legally
offer commercial licenses for code that includes your Contribution.

## 2. Ownership

You **retain full copyright** to your Contribution. This CLA does not
transfer ownership — it only grants the Owner the rights described in
Section 1.

## 3. Original Work

You confirm that:

- Your Contribution is your **original work**, or you have the legal
  right to submit it.
- Your Contribution does **not** violate any third-party copyright,
  patent, trademark, or trade secret.
- If your employer has rights over work you create, you have received
  permission to submit the Contribution, or your employer has waived
  such rights.

## 4. No Warranty

Your Contribution is provided **"as is"**, without any warranty,
express or implied, including but not limited to warranties of
merchantability or fitness for a particular purpose.

## 5. Notification

If you become aware of any fact or circumstance that would make these
representations inaccurate, you agree to notify the Owner promptly at
[oxyzenQ@proton.me](mailto:oxyzenQ@proton.me).

## 6. Acceptance

You accept these terms by either of the following, whichever you use:

- Submitting a pull request whose commits carry a `Signed-off-by:`
  line (DCO-style), produced by `git commit -s` — the flag appends
  the line from your configured git identity, for example:

  ```text
  Signed-off-by: Your Name <you@example.com>
  ```

- Commenting `I have read the CLA and I agree` on your pull request.

The sign-off certifies that the Contribution was authored by you (or
prepared under your direction) and that you have the right to submit
it under this CLA — the same standard the Linux kernel, Docker, and
Git itself run on.

A CI gate enforces this acceptance on every pull request
(`.github/workflows/cla-dco.yml`, night-master-hardening-1): a pull
request whose commits lack the `Signed-off-by:` line and which
carries no agreeing comment from its author is marked failing until
one of the two options is added. Bot-authored pull requests and the
owner's own pull requests are exempt (a bot cannot accept legal
terms; the licensor holds every right already), and the `cla-exempt`
label is the owner-granted exemption lane for the rare human pull
request that needs it.

## 7. Contribution Discipline

Contributions land through the same gates the Owner's own work does:

- **English-only tree** — comments, docs, script text, and string
  literals alike. Chat with the Owner may be mixed-language; committed
  artifacts never are.
- **Gate-keepers green** — `./scripts/build.sh check-all -q` and
  `./scripts/gate-keepers.sh` must pass on every commit you propose.
- **Kernel floor 6.1** — no compatibility lane for 5.x or any legacy
  system, ever.
- **No serde anywhere first-party** — the dependency ban is the
  owner's law, enforced in deny.toml and
  scripts/gates/check-dep-bans.sh.
- **Proof rides behavior** — a change the proof battery covers needs
  the battery's green run (CI's Proof lane owns the verdict).
- **Commit shape** — micro commits, one purpose each, pure English,
  no emoji, with the `Signed-off-by:` line.
- **No version bumps, no tags** — the Owner alone decides versions and
  release tags. A contribution that touches version fields will be
  asked to drop that change.

The full contributor walkthrough lives in
[CONTRIBUTING.md](CONTRIBUTING.md).

**Contact:** [oxyzenQ@proton.me](mailto:oxyzenQ@proton.me)

**Last Updated:** 2026-12-16

<!-- ZENICTRA_DISCLAIMER -->
<!--
  Documentation Disclaimer — read before relying on any data point.

  This document may contain stale data, hardcoded counts, or outdated
  file paths and symbol names. Maintainers update source code but may
  forget to sync every doc — perfect sync across every .md file is a
  known maintenance burden with diminishing returns.

  Source code (`src/**/*.rs`, `ebpf/src/**/*.rs`) is the single source of
  truth. Always cross-check against the actual source files before
  relying on any specific number (target count, LOC, rate bound),
  file path, function name, or config key.

  If you find a discrepancy, please open a PR — the doc is wrong, not
  the source.
-->

