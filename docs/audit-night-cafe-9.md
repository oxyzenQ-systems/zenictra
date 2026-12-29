<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cafe-9 audit (2026-12-29)

The owner's asks, as the night received them, after night-cafe-8's
second landing: (1) the tool-chain itself — check the git sandbox's
default and override hooks with a TEST commit, and if any commit
comes out carrying a foreign `Co-Authored-By` trailer, that injector
is disabled before anything touches main, then tested again (the
disable must be proven, not claimed); (2) the set-master window's
drag — the **adaptive-oQs-v7 method** (the owner's own name): a
grip hold self-freezes the window's heavy effects after a 200 ms
confirm, the move rides cheap, and the unfreeze waits 200 ms past
the release; the point is the move's overhead, the blink-move bugs
and the glitches the maintenance cost keeps paying for; (3)
codename-storm's color — still gold, should be **cyber storm violet
purple**; (4) the boot setup — CI's lane passes but the owner's real
machine still read `cannot open /dev/uinput: Permission denied`
seven minutes after boot with the rule and both units installed:
the boot hand-over is a gimmick somewhere, find and fix it. Every
claim below names what it was checked against.

## 0. The trailer probe — the injection points, read and tested

The ask: verify with a commit, not with an inspection alone. The
inventory first: the repo's `core.hooksPath=.githooks` carries ONE
hook (`pre-commit`, the gate) — no `prepare-commit-msg`, no
`commit-msg`, so nothing in the repo can rewrite a message (a
pre-commit hook runs before the object exists; it can only reject).
No `commit.template` anywhere (repo, global, system). No `GIT_*`
message machinery in the environment (only `GIT_EDITOR=true`). The
foreign `Co-Authored-By: Z CLI <noreply@z.ai>` trailer the owner
saw therefore had exactly one injector: the assistant's own hand,
following an out-of-repo instruction — the instruction the owner's
word retires this night. The empirical probe, twice:

1. A scratch repository in `/tmp` (`git init`, the owner's
   identity, `git commit -F -`): the produced message is the
   supplied text byte-for-byte — zero injected lines, zero
   trailers, `grep -c z.ai` = 0.
2. The repo's own hook path, on a throwaway branch inside the
   clone (never main, never pushed): the pre-commit gate ran its
   full sweep (the version mirror, the staged permissions, the
   actions-pin report) and the message came out byte-for-byte the
   supplied text again — zero injected lines, `grep -c z.ai` = 0.

The disable is therefore structural, not a config flip: the only
writer of a commit message under this tool-chain is the text handed
to `git commit -F -`, the repo's hooks cannot append, and the
out-of-repo instruction is retired by the owner's own word. Every
night-cafe-9 commit carries the same post-commit check before its
push: `git log -1 --format=%B | grep -c z.ai` must read 0. The
owner's trailer (`Co-Authored-By: oxyzenQ-zenlysiumZV1 (100T-p
custom neuralnet) <noreply@oxyzenQ-zenlysiumZV1.private>`) rides
every commit from here on; the night-cafe-8 heads keep their
historical trailers in place — no history rewrite (the ruleset's
own law: never, revert only).

## 1. codename-storm — the storm violet, the gold retired

The owner's word: "codename-storm is still gold, it should be cyber
storm violet purple." The first landing read the ask's "golden x
storm violet" as a gold start (#FFD700) into a violet dark; the
revision retires the gold. The start is the W3C CSS Color Module's
**darkviolet #9400D3** — a source whose value IS its measurement,
the same standard the first landing used for the gold — walking
into **#24122B**, the end that never moved: it was darkviolet's own
hue at true dark all along, so the revision makes the WHOLE pair
one violet family (HSL 282, 100%, 41% into 282, 41%, 12%).

The distinctness, measured before the byte moved: **oklab dE 0.118
against oQs's #A855F7** — above the row's smallest gap (the Tron
pair's 0.080), byte-distinct, and the violet the pair walks is one
hue-family step from the brand's 270.7 (282 against 271) while a
quarter of lightness below it: two seats on the purple family that
read apart on the panel. The alternatives were computed and refused
for cause: blueviolet #8A2BE2 (dE 0.095 — too near the brand),
purple #800080 and rebeccapurple #663399 (dE 0.2+ — muted, less
cyber, rebeccapurple hue 270 = the brand's own hue), electric
violet #8F00FF (dE 0.103 — vivid but no named standard behind it).

Pinned: the storm bytes `#9400d3` -> `#24122b` (the settings pin),
the dark-end law over ALL (the end's 17.55:1 and 12% lightness are
the old numbers — the end never moved), the theme row of eleven.
The instrument's named-colour section carries the revision with the
history (darkviolet the start; the gold's derivation line still
printed, labeled retired). README's pill list, RULES's theme row,
CREDIBILITY row 69 (rewritten) and row 71 (added) carry it.
