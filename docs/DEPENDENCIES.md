<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# The dependency ledger — and why the GUI has no toolkit

> The two questions this file answers, so nobody has to ask them
> twice: **"is the GUI really from scratch, without KDE/Qt/COSMIC
> or any GUI toolkit?"** — yes, and here is the exact stack — and
> **"does it carry bloat dependencies?"** — here is every crate in
> the graph, each with its job, and the gates that keep it that
> way. Audited 2026-12-29 (night-cafe-4); the counts were measured
> with `cargo tree`, not estimated.

## The one-paragraph answer

zenictra's overlay — the bubble field, the oQs-control window, the
cinematics, the fonts — is painted by zenictra's own code directly
into its own shared-memory buffers, over a raw
[wayland-client](https://crates.io/crates/wayland-client)
connection. There is no widget toolkit, no layout engine, no CSS,
no scene graph, no font rasterizer and no image decoder anywhere in
the graph: the wayland crates are PROTOCOL BINDINGS (the wire
format and the event dispatch, the same class of crate as `libc`),
not a GUI framework — everything a toolkit would do, this tree
does itself, in files you can read in an afternoon. The whole
resolve graph — the shipped binary plus its build plumbing — is
**64 unique crates**, and the direct dependencies are **11**.

## The direct dependencies, each with its job

| crate | lane | the job — and the honest boundary |
| --- | --- | --- |
| `aya` 0.16 | eBPF | The userspace half of the pure-Rust eBPF stack: load, fentry attach, pinned maps, the ring buffer. Paired with `aya-ebpf` 0.3 in the detached `ebpf/` crate. |
| `clap` 4 | CLI | The seven verbs' argument parsing. The CLI surface only — it never touches the render or the input path. |
| `nix` 0.31 | syscalls | The audited API surface: signal, poll, user, fs — the feature list is exactly the used gates (a narrower nix than most CLIs pull). |
| `libc` 0.2 | syscalls | The raw BPF syscalls (`src/ebpf/bpf_syscall.rs`) where aya's typed API cannot reach, plus the memfd/mmap/poll calls in the overlay. |
| `sha2` 0.11 | integrity | The tree's ONE SHA-256 (RustCrypto, pure Rust, no build script): the config seal (`src/settings/settings_hash.rs`) and, from night-critical-estate-2, the release identity lane's digest of the running executable. The owner's standard: no digest implemented by hand where a standard library provides it. |
| `blake3` 1 | integrity (retiring) | The config seal, the setup ledger's fingerprints, the release self-hash. `default-features = false` with `std`+`pure`: no C, no asm — the supply-chain surface the tree refuses. |
| `wayland-client` 0.31 | GUI wire | The Wayland connection, event queue, proxy dispatch. Protocol only — zero widgets, zero drawing. |
| `wayland-protocols` 0.32 | GUI wire | The standard protocol definitions (xdg, the seat, the output). |
| `wayland-scanner` 0.31 | GUI wire | Compile-time codegen: turns protocol XML into Rust bindings. Its `quick-xml` pull parses PROTOCOLS at build time, never at runtime. |
| `wayland-backend` 0.3 | GUI wire | The socket/syscall plumbing under wayland-client (and the `wayland-sys` FFI declarations). |
| `bitflags` 2 | GUI wire | The protocols' flag types. |

The two protocol XMLs that matter for a desktop overlay — wlr's
layer-shell and cursor-shape — are vendored under `third_party/`
and compiled to bindings at build time; they are the only
third-party source files in the render path, and they are protocol
definitions, not code.

## What is NOT in the graph (and the gate that keeps it out)

No `gtk*`/`qt*`/`iced`/`egui`/`slint`/`cosmic-*` — no toolkit of
any kind. No `winit`/`tao` (no windowing abstraction — Wayland
only, by law). No font stack (`freetype`, `fontdue`, `ab_glyph`,
`rusttype`, `harfbuzz` — none: the face is this tree's own glyph
tables). No image codecs (`png`, `image` — none at runtime). No
`serde` family — **banned by name**, enforced by
`scripts/gates/check-dep-bans.sh` on every push (the root resolve
cannot acquire it even transitively; the one documented carve-out
is aya-ebpf's host-side build probe, which never compiles into the
shipped object). No wildcard versions (`deny.toml` denies them),
no non-crates.io sources, no C toolchain at build time (blake3's
pure path; musl static-pie otherwise). `cargo deny` runs in CI
over every tracked lock.

## The from-scratch inventory — who does the toolkit's job

| the toolkit's job | zenictra's own file | the craft |
| --- | --- | --- |
| Fonts | `src/overlay/font.rs`, `font_glyphs.rs` | The estate's own 5x7 face + the krypton "crystal-cut" variant, hand-cut glyph tables, a descender row, a field anti-aliasing pass — no rasterizer, no vector hints, byte-pinned. |
| 2D rendering | `src/overlay/scene/paint_*.rs` | A hand-rolled pixel pipeline: true-pixel SDF silhouettes (`bubble_paint.rs`, `paint_cell.rs`), an oklab-only color module (`oklab.rs` — every gradient, bevel and blend walks it), premultiplied src-over composition. |
| Damage tracking | `region_live.rs` (the whole-surface `damage_buffer`) | Full-frame render into a release-synced slot and the WHOLE surface damaged on every commit; whatever cell-granular diff runs is the COMPOSITOR's — the "player's diff engine" the earlier records named was never in this tree (the night-cafe-8 blink audit corrected this row). The ambient rim lane skips a beat when every slot is held rather than tearing a frame. |
| Double buffering | `src/overlay/scene/buffers.rs` | Release-synced shm slots over own memfd pools — the compositor's read and the renderer's write never share pixels. |
| Layout | `src/overlay/scene/window.rs` | The oQs-control's one placement pass — labels, rows, rules, wrapping, hit rects — pure, pinned, one geometry law for paint and hit-test. |
| Input | `scene/dispatch_*.rs`, `chrome.rs` | The input-region law (click-through, rings, the panel's own rects), pointer/touch adoption, the hit-test — Wayland regions, no event-translation layer. |
| Animation | `scene/cinema.rs`, the tick clocks | Eased one-shots and ambient loops on wall-clock accumulators — no tweening library. |
| Theming | `settings_enums.rs`, `oklab.rs` | Seven shapes, eleven themes (five measured from their sources at night-cafe-8: the aurora, the storm, the laser's line, and the Tron: Legacy pair), the live color — arithmetic, not a style system. |

## Why from scratch is the honest engineering choice here

- **Latency is the product.** A toolkit's frame walks a layout
  pass, a scene graph, and its own damage tracking between the
  keypress and the pixel. zenictra's press lands at the kernel's
  tap and the paint walks straight from the ring event into the
  shm buffer — the measured injection path is pinned in the
  supermassive lanes, and no abstraction layer stands between the
  eBPF record and the pixel.
- **The pixel is the contract.** The estate's tests pin BYTES —
  the bevel's half-plate pixel, the ramp's exact row colors, the
  crest's phase. Every painter is a pure function over a buffer
  a test can render headless. Behind a toolkit those bytes would
  be the toolkit's implementation detail, unpinnable.
- **The niche is layer-shell.** The overlay is not an app window:
  it is a click-through layer above the game, with input regions
  shaped per-mode, no decoration, no window management. No
  mainstream toolkit serves that shape as a first-class citizen —
  the raw protocol is the short path.
- **The audit surface stays small.** 64 crates, no FFI beyond the
  Wayland socket and the kernel calls, no serde, no image parsers
  — a graph a reviewer can hold in their head. That is a security
  posture, not an aesthetic.

## The cost, said plainly

Every feature is hand-built: the face has one weight and fixed
sizes (bitmap glyphs, not vectors); there is no accessibility
toolkit integration (no ATK/AT-SPI bridge — a real gap, named);
no IME composition; no runtime theming format (the settings file
is the theme system); localization beyond the glyph table's
coverage is manual. The never-be charter in the README owns these
deliberately — this file does not sell them as virtues, it prices
them.

## Re-verify it yourself

```
cargo tree --depth 1          # the 10 direct dependencies
cargo tree --prefix none | grep -c .   # the graph, counted
grep -icE "gtk|qt6|iced|egui|slint|winit|fontdue|harfbuzz|serde" Cargo.lock  # 0
./scripts/gates/check-dep-bans.sh      # the serde law, live
cargo deny check              # sources, wildcards, advisories
```

The audit record for the night this file was written is
[audit-night-cafe-4.md](audit-night-cafe-4.md).
