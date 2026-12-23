<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# src/ Rules — Structure and Headers

> The colocated reminder of the rules that govern everything under
> `src/` (and `test/`). The canonical, full policy text lives in
> [docs/RULES.md](../docs/RULES.md); this file exists so a contributor
> standing in the source tree sees the rules without going digging —
> the same convention as cosmostrix's and zyntralium's `src/RULES.md`.

## Directory Discipline

- **Root single-file policy (night-compact-2)**: `src/` root holds
  exactly ONE `.rs` file — `main.rs` — and it stays bootstrap/wiring
  only: parse, dispatch, exit. No new `.rs` file may be placed
  directly at `src/` root; every module lives in its subsystem
  directory as `dir/mod.rs` (the cosmostrix and zyntralium
  Single-File Policy convention). The seven root files that drifted
  (`lib.rs`, `config.rs`, `inject.rs`, `keys.rs`, `mtouch.rs`,
  `output.rs`, `settings.rs`) moved into their subsystem
  directories in this same change, module tree unchanged.
- `src/` is organized by subsystem directory, each with a `mod.rs`
  that owns module declarations: `cli/`, `commands/`, `config/`,
  `ebpf/` (the userspace loader lane, with `attest/` beneath it),
  `info/`, `inject/`, `keys/`, `mtouch/`, `output/`, `overlay/`,
  `settings/` — plus `bin/`, the Cargo-conventional home of the
  secondary binaries (`overlay-spike.rs`, the scene spike).
- New modules join an existing directory when they belong to that
  subsystem; a new directory is created only for a genuinely new
  subsystem (a new verb goes in `commands/`, a new render surface in
  `overlay/`, a new virtual device in `inject/` or `mtouch/`).

## The Cross-Crate Reachability Law

- The tree's contract surfaces serve consumers across the crate
  boundaries: the eBPF crate (`ebpf/src/main.rs`) and the fuzz
  harness (`fuzz/fuzz_targets/`) compile the shared sources via
  `#[path]`, the overlay spike bin (`src/bin/overlay-spike.rs`)
  proves the scene on the real desktop, and the test families pin
  every module. Reachability from `main()` is therefore NOT the
  reachability that matters — the dead-code allows ride the harness
  declarations (`src/main.rs`, `src/bin/overlay-spike.rs`), never
  the shipped subsystem sources.
- The `#[path`-included sources keep their purity law:
  `src/keys/mod.rs`, `src/ebpf/filter.rs`, and `src/overlay/font.rs`
  carry no `crate::` paths at all (the fuzz include law — a
  crate-import-free file compiles identically inside any harness);
  the `.github/workflows/fuzz.yml` guard greps for it on every run.

## Tests Live Under test/

- The test families live under the single top-level `test/` tree,
  wired INTO the modules they pin via `#[cfg(test)]` +
  `#[path = "../../test/<family>_tests.rs"] mod tests;` — the module
  position is unchanged, so the tests read `super::*` and every
  family compiles exactly once, inside the module it pins. The
  depth of that `#[path]` always counts from the file carrying it
  (`../../test/` from `src/<sub>/mod.rs`).
- `autotests = false` in the manifest: the test tree is not a set of
  standalone crates — it is the modules' own test modules, colocated
  by wiring, compiled by the binary's test harness.

## Every File Carries Its License

- Every `.rs` file — `src/**`, `test/**`, `ebpf/src/**`, `build.rs`,
  every harness — opens with the SPDX header:

  ```rust
  // SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  // SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
  ```

- The eBPF crate under `ebpf/` keeps its own dated nightly pin and
  its own toolchain law (see `ebpf/rust-toolchain.toml`); the stable
  root pin governs everything outside it — the stable/nightly
  boundary is a directory law.

The full policy lives once in [docs/RULES.md](../docs/RULES.md).
