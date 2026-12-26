<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-enjoy audit (2026-12-26)

The owner's ask: the root README must tell the project is not a
toy, with the owner's own words as a project principle — "Natural
growth, No marketing, No hype" — placed under `## Philosophy`,
right after the heading and before `### What X IS`. Every claim
below is either a checked fact or an honest statement of what was
not run.

## 1. What landed

The root README had no `## Philosophy` section: its two "what
zenictra is / will never be" sections stood unwrapped at the top
level (`##`). The shape the owner described is the zyntralium
README's (read at `main`: `## Philosophy`, then `### What
zyntralium IS`, then `### What zyntralium will NEVER be`), so the
root README now carries the same shape:

- a new `## Philosophy` section opens the body, the owner's line
  its lead, verbatim, as a blockquote, with one sentence of gloss
  under it;
- `## What zenictra IS` and `## What zenictra will NEVER be — the
  never-be charter` nest beneath it as `###`, their text unchanged.

## 2. What was verified

- Anchor safety: a GitHub slug comes from the heading text, which
  did not change, and a tree-wide sweep for anchors into the two
  headings (`what-zenictra-is`, `what-zenictra-will-never`,
  `README.md#`) found none.
- No parser depends on the headings: the only README readers in
  the tree address `IP-EVIDENCE/README.md`, and the release lanes
  copy the root README as one flat file.
- The `.markdownlint.json` contract holds by reading: the lead is a
  blockquote, not a bold single-line paragraph (MD036), the
  heading levels step down one at a time (MD001), and every heading
  keeps its blank-line margins (MD022).

## 3. Limits, stated

- No markdown lint lane runs on this tree — CI's lint quad is
  actionlint, yamllint and codespell — so the markdown verdict in
  section 2 is a reading of the rules, not a tool's output.
- The gloss sentence is the writer's restatement of the owner's
  principle; it makes no claim about adoption, users or growth.

Docs-only; no code, no pins, no version move.
