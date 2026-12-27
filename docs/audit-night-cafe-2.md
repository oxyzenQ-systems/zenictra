<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cafe audit, round two (2026-12-27)

The second night-cafe session, with the night-enjoy and
night-depth-cleanup asks riding along. The first night-cafe
(2026-12-25, [audit-night-cafe.md](audit-night-cafe.md)) already
carried the reference's UX byte comparison, the tree contracts,
and the junk-law re-verification; this round closes the
remainders the first pass left. Every verification below ran
against the reference clone itself, not against memory.

## 1. night-enjoy: the Philosophy line — already in HEAD

The ask ("Natural growth, No marketing, No hype" in Philosophy,
right after the heading, before the IS subsection) landed with
the 12-26 round and rode into this session's base: the quote
line, then the "not a toy" sentence, then `### What zenictra
IS` - exactly the requested position. Nothing to add - a second
line would be a duplicate (the tell-once law). Verified,
skipped.

## 2. One engine, one name - the hyphenated stray retired (d7ed309)

The first cafe round fixed the sheet's engine row; the
hyphenated spelling "zenictra-oxyzenQ-77ADC" survived in 33
places across the live tree. It is retired across every live
surface (seven source modules, two proof scripts, the README,
four living docs) - exactly one name remains: oxyzenQ-77ADC,
full form oxyzenQ-77ADC (Adaptive Dynamic Curiosity). The dated
records (the audit archives, the changelog's dated headings)
keep their own spelling: history is not renamed.

## 3. The ignore law closed to the reference's shape (ced2bf0)

The three gaps the reference carries and this tree lacked:
`!.env.example` (the example is documentation, not a secret),
`.idea/` and `.vscode/` (editor state is the contributor's),
and `*.o` at any depth (the tracked ebpf-prebuilt objects are
immune by git's own law - an ignore rule never touches a
tracked file; the reference's exact shape, it ignores *.o and
commits its embedded objects). Verified live: a stray .o is
ignored, the tracked prebuilt still lists in the index, the
example checks in.

## 4. The README restructured into the reference's shape (0023197)

Demo and Why lead, Quick Start holds Requirements and the
install lanes (the old Build rides under it as Install from
source), the Project contract becomes Safety Features,
Architecture carries the tap/player story and the Repository
layout, Philosophy - the owner's line still first after its
heading - moves behind it, Branches joins as the one-table
shape. Every existing block moved byte-identical: each
section's sha256 conserved through the move, checked by the
restructure script itself. The tail already mirrored the
reference (Roadmap, Support, the licensing sections).

## 5. Verified against the reference, no delta found

- **The UX surfaces** (-h, -V, --check-update, doctor): the
  first cafe round's byte captures fixed the last deltas; this
  round re-verified at the source level against the reference
  clone - banner frame, tier laws, the flag_row column at 19,
  the single-line version header, the doctor field rows. What
  differs is product content, not style.
- **ebpf-prebuilt**: tracked, exists, mirrors the reference's
  manifest + objects shape (the reference has two embedded
  objects, this product has one tap).
- **actionlint.yaml: skipped again, same reason as round one.**
  The reference's file allowlists ubuntu-26.04 labels its fleet
  uses; this fleet runs ubuntu-24.04 everywhere. Imitation
  without the cause is the over-engineering the owner's law
  forbids.

## 6. night-depth-cleanup: the tell-once sweep (9722995)

The depth pass over the living docs (the audit archives
excluded - dated records keep their own truth): no stale
cross-reference survived the restructure (nothing in the tree
names the README's old section positions), and the
duplicate-line census across the live docs found one shared
line - a runnable command's spelling, not a law told twice. The
one real duplication was born this round and is fixed: the new
Why section's sharpness bullets restated Philosophy's identity
rows; they now carry the facts Philosophy does not (the formal
verification lanes, the reproducible chain with its pinned
prebuilt objects, the living pin tables). Each law, one home,
pointers between them.

## 7. Limits, stated

- The CI lanes are product-scaled, not reference-identical: this
  product has no server fleet or PR-ship lanes; the lane HOUSE
  (names, pins, the lint quad, the gate set) is the same.
- The UX verdict is source-level this round (the toolchain-free
  session; the CI owns execution); the first cafe round's
  captured-byte comparison stands as the byte-level evidence.
- The doc-index and changelog entries ride this round's final
  commit; the CI watch follows to green.
