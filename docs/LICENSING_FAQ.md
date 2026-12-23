<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# zenictra Licensing FAQ

Short answers to the questions that reach the licensing inbox most.
The authoritative documents are [LICENSE](../LICENSE) (AGPL-3.0-only),
[COMMERCIAL_LICENSE.md](../COMMERCIAL_LICENSE.md) (the commercial
offer), and [TRADEMARK.md](../TRADEMARK.md) (the Marks).

## Can I use this at my company for free?

Only if you comply with AGPL-3.0 — which means, among its obligations,
open-sourcing your modifications and integrations and offering them
under AGPL-3.0-only to anyone you distribute to. If that works for you,
use it for free with the project's blessing. If your company cannot or
will not meet the copyleft obligations, buy a commercial license —
that is exactly what it is for. See
[COMMERCIAL_LICENSE.md](../COMMERCIAL_LICENSE.md) for who needs one.

## Which tier do I need?

Tiers follow your total annual revenue:

| Your annual revenue                | Tier                                 |
| ---------------------------------- | ------------------------------------ |
| No commercial use (hobby/personal) | Personal (free, AGPL-3.0)            |
| Solo dev / freelancer, < $100K     | Professional                         |
| $100K – $10M                       | Business                             |
| > $10M, internal use only          | Enterprise Internal                  |
| Embedding in a shipped product     | OEM / Redistribution                 |

The tier matrix is not echoed here: the license's own matrix
([COMMERCIAL_LICENSE.md](../COMMERCIAL_LICENSE.md)) is its one
home, so it can never drift between copies.

Redistribution under your own terms is the OEM / Redistribution tier
regardless of revenue — it is the only tier that carries
redistribution rights.

## Isn't $366,000/year for an OEM license too expensive for a floating bubble?

Compare it to what the license replaces, not to the bubble's size.
The OEM tier licenses the embeddable architecture — the eBPF input
tap, the daemonless control plane, the layer-shell overlay, the
single-input-path discipline, and the proof-battery method — not a
desktop toy. Reaching that shape in-house means an estimated 6–12
months of R&D (an estimate from the architecture's surface, not a
measurement) and kernel-side bug risk that never leaves; the full
framing lives in
[COMMERCIAL_LICENSE.md](../COMMERCIAL_LICENSE.md#4-what-youre-actually-licensing).
Against commercial embedding benchmarks — large-OEM Qt Commercial
deals are commonly cited in the $500K–$2M range, Elastic OEM
agreements in the $250K–$2M range (ballpark figures, not quotes) —
$366,000/year for the redistribution rights (maintenance at the
owner-set 20% figure, $74,000/year) sits inside the industry band.
The former $79,999/year annual path and the $129,999 one-time
perpetual lane are both retired (2026-12-23); buyers who purchased
before the raise keep the price they bought, for the term they
bought — the grandfathering rule the license's Notes carry.

## Can I license two different embedded products separately?

Yes — each embedded product needs its own OEM license (its own
term, its own license PDF): a license for Product A does not cover
Product B, whatever the tiers. Multi-year terms carry the
owner-discretion discount the license's Notes name (20% off a
2-year term, 30% off a 3-year term).

## Do contributors need to sign anything?

Yes, in the lightweight DCO sense: every commit carries a
`Signed-off-by:` line (`git commit -s` appends it from your git
identity), and that line is the acceptance of the
[Contributor License Agreement](../CLA.md). The CLA grants the Owner
the right to relicense contributions — the legal foundation the
dual-license offer stands on, since a commercial license cannot
lawfully cover code the contributor did not allow to relicense —
while contributors keep full copyright of their own work. No separate
document to sign, no paperwork to mail; an agreeing comment on the
pull request works too. The acceptance is enforced on every pull
request by the CLA/DCO gate (`.github/workflows/cla-dco.yml`).

## How do I pay?

USD-pegged, arranged directly with the owner: send the licensing
inquiry ([oxyzenQ@proton.me](mailto:oxyzenQ@proton.me)) naming your
tier and term, and the owner replies with the private, one-time
payment arrangement for your case — verified by both sides before
any money moves. This repository publishes no payment addresses, and
it never will: public addresses are a phishing hazard, and a retired
address can never be reclaimed. [Open Collective](https://opencollective.com/oxyzenQ-systems)
is the one public support lane for donations, not license payments.
Full instructions:
[COMMERCIAL_LICENSE.md § Payment](../COMMERCIAL_LICENSE.md#7-payment).

## Do I need a license for hobby use?

No. AGPL-3.0 covers personal, hobby, educational, and non-commercial
research use completely — no payment, no registration, no ask. The
free path is not a trial.

## Can I rebrand and sell it?

No. Two separate locks apply:

1. **Redistribution** of zenictra or a derivative under your own terms
   requires the OEM / Redistribution tier of the Commercial License —
   see [COMMERCIAL_LICENSE.md](../COMMERCIAL_LICENSE.md).
2. **The Marks** (name, logo, branding) are governed by
   [TRADEMARK.md](../TRADEMARK.md) and require separate trademark
   permission for any rebrand or relaunch — a commercial source
   license does not grant them.

Both locks must be opened to rebrand and sell: the OEM / Redistribution
tier **plus** trademark permission.

## What if I just take it — fork it illegally, close the source, and sell it?

Then you are the person the licensing docs warn about. Taking
zenictra's code — stealing it, forking it illegally, stripping the
license, or building a closed-source commercial product on it —
without contacting the owner (rezky_nightky / oxyzenQ) and paying
for the license is theft — not a gray area: a breach of
AGPL-3.0-only and the Commercial License alike. The honest
options are exactly two: open-source what you build under
AGPL-3.0-only (free and first-class), or buy the tier your revenue
honestly matches. Closed source without a license is not a third
option — it is the one this warning exists for.

## More questions?

Email [oxyzenQ@proton.me](mailto:oxyzenQ@proton.me) or open an
issue on [GitHub](https://github.com/oxyzenQ-systems/zenictra).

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
