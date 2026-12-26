<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# audit — night-compact-2 (2026-12-23)

## The tree wears the family's single-file law, and the roadmap stops promising

### The gap

Two verdicts from the owner, both structural:

1. **The roadmap's M3 did not fit the estate as it stands.** The
   entry named two candidates — a per-bubble size override and
   multi-output support — that the tree verifiably does not carry
   (`src/config/mod.rs`'s `Bubble` holds key/x/y/mode/inject, no
   size field; the scene spans one output), while the roadmap's
   stance row promised "nothing". A list of named candidates under
   a nothing-is-promised law reads as a promise with a disclaimer.
2. **The source tree drifted from the family's shape.** The mature
   siblings (zyntralium, cosmostrix) hold their `src/` root to
   exactly one `.rs` file — the bootstrap — with every module in
   its subsystem directory as `dir/mod.rs` (the cosmostrix
   Single-File Policy). zenictra's root carried seven: `lib.rs`,
   `config.rs`, `inject.rs`, `keys.rs`, `mtouch.rs`,
   `output.rs`, `settings.rs`.

### The design

- **The M3 entry is gone.** The roadmap reads M0, M1, M2 — DONE,
  each claim verified against the tree during this session's audit
  (the lifecycle verbs, the eBPF filter, the ring and pin, the
  layer-shell scene, the uinput pointer and the oxyzenQ-77ADC multitouch
  supersession, the serde-free config and its edit mode and its
  drag-save) — and the future as deliberately uncommitted: no
  feature families, no named candidates, nothing promised. The
  limitations section's one-output line and the no-feature-families
  law row say the same in the same breath. The M2 entry's bubble
  ceiling was corrected in the same session — 100 at landing, 50
  since night-masterzen-2's key law — so no reader mistakes the
  ceiling.
- **The root single-file policy, adopted.** The six loose modules
  moved into their subsystem directories (`git mv`, content
  untouched — module paths are unchanged, every `crate::config`
  resolves as it always did). `lib.rs` retired: it held only the
  module declarations and the tree's prose index — the tree now
  rides `main.rs` with the index, and the userspace-library target
  existed only to share that tree between two bins. The spike bin
  proves the scene through the same `#[path]` include shape the
  eBPF crate and the fuzz harness already ride (the five modules
  its closure needs: config, inject, mtouch, overlay, settings),
  with `test = false` so the included families' tests keep owning
  one home — the binary's harness — instead of a second
  `#[path]`-resolved copy.
- **The cross-crate reachability law, stated where it bites.** The
  tree's contract surfaces serve consumers across the crate
  boundaries; the dead-code allows ride the harness declarations
  (`src/main.rs`, `src/bin/overlay-spike.rs`), never the shipped
  sources — the fuzz harness's own doctrine ("the allows ride the
  HARNESS modules"). The colocated `src/RULES.md` names the
  discipline, the include purity law, the test wiring's depth rule,
  and the license header law where a contributor stands in the
  tree.
- **The one lane that rode a target name, retargeted.** The miri
  runner rode `--lib` because the library target owned the test
  families; the families ride the binary's harness now, so
  `scripts/lib/miri.sh` and `workflows/miri.yml` ride `--bins` —
  the same interpreted set, the doc-test lane still never compiles
  under the interpreter, the compactness band untouched.
- **The living path pins synced.** `docs/RULES.md`'s only-writer
  row (`src/config/mod.rs`), the innovation ledger's settings
  instrument row, the fuzz include-law guard's file list, the fuzz
  target's `#[path]`, and the keys family's header comment. The
  dated audit records keep their history — history is what they
  are for.

### The verdict

Rootless, before the push, on the pinned 1.98.1 toolchain with the
bootstrap's eBPF pair (the dated nightly 2026-09-18, bpf-linker
0.11.1 sha-pinned):

- `cargo build --bins` green — both binaries, the spike's include
  shape compiling the five subsystems clean;
- `cargo fmt --check` clean after one import-order nit;
- `cargo clippy --all-targets --locked -- -D warnings`
  zero-warning;
- `cargo test --locked` green — the full suite, every family
  compiling once, inside the module it pins;
- the include-law grep green (`src/keys/mod.rs`,
  `src/ebpf/filter.rs`, `src/overlay/font.rs` carry no `crate::`
  paths);
- the living-doc sweep green: no `M3` and no `src/lib.rs` outside
  the dated records;
- the commit gate green on the staged change.

What the change deliberately did not do: no version bump, no verb,
no flag, no band widened, no behavioral line moved — the tree's
byte-for-byte semantics are the previous commit's, re-homed.
