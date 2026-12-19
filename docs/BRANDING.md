<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# zenictra — Branding

**Project:** zenictra
**Author:** rezky_nightky (oxyzenQ)
**Repository:** https://github.com/oxyzenQ-systems/zenictra
**Contact:** oxyzenQ@proton.me

---

## Name Usage

The project name is **zenictra** (all lowercase) in every context —
prose, titles, headings, code, CLI output, comments, commit subjects,
and file paths. There is no context where a capital first letter or
an internal capital is correct, including the start of a sentence.
The one exception is the environment-variable and binary-name
identifier family (`ZENICTRA_*`), which is uppercase by the shell's
own convention.

When one word is needed for the CLI surface or a config path, it is
`zenictra` — never capitalized, never stylized, never an acronym.

## The Binary and the Verbs

The seven verbs are lowercase and permanent: `attach`, `on`, `off`,
`edit`, `detach`, `status`, `sig` (`edit` since
night-masterclass-5, `sig` since night-signature-advanced-1). The
overlay spike binary is `zenictra-overlay-spike` — one hyphen, all
lowercase. The pin plane is `/sys/fs/bpf/zenictra/`; the only
persistent state is the config file
`~/.config/zenictra/zenictra.toml` (XDG respected — there is no
state home; nothing else ever writes a byte). These names are part
of the contract surface and do not get renamed between releases.

## The Marks

The name, the logo (shipped: the frozen master
`assets/zenictra-original-logo-2026.png`, governed by
[TRADEMARK.md](../TRADEMARK.md), frozen under
[MASTER-ASSET-GOVERNANCE.md](MASTER-ASSET-GOVERNANCE.md), provenance
in [IP-EVIDENCE/](../IP-EVIDENCE/README.md)), and the phrase family
around them are the owner's marks — NOT covered by the AGPL license
that covers the source. Forks MUST use a different name and different
branding, MUST preserve the license, and MUST state clearly that they
are derived from zenictra but not endorsed by rezky_nightky
(oxyzenQ).

## The House Voice

- Statements carry facts, not adjectives: "the tap is fast" is not a
  sentence; "median 0.0 ms, max 0.3 ms (bound 200 ms)" is.
- Every claim names its instrument: the lane, the command, or the
  file a reader can run or open.
- Skips are named, supersessions are dated, and the phrase
  "mature enough" does not appear — something is measured, or it is
  declared open and named.
- English-only tree: Latin palette, no emoji, no mixed languages
  (the gate law; the chat session may be mixed, the tree never is).
