// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The Wayland overlay lane — the layer-shell bubble and the
//! multi-bubble scene.
//!
//! The compositor-protocol problem, isolated from the kernel problem
//! on purpose (the milestone's own law): this module knows nothing
//! about eBPF, the control map, or the ring buffer. It renders on a
//! `zwlr_layer_shell_v1` surface (the protocol KDE Wayland ships, the
//! same lane the KDE panels use), `exclusive_zone(-1)`, keyboard
//! interactivity off, and — in play mode — an EMPTY input region so
//! clicks pass through to whatever is below. The edit mode flips the
//! input region to the whole output and drags bubbles.
//!
//! Layout:
//! - [`protocol`] — the generated `zwlr_layer_shell_v1` bindings (the
//!   vendored protocol XML lives in third_party/).
//! - [`font`] — the embedded 5x7 letter glyphs (A-Z), no font
//!   dependency.
//! - [`bubble`] — the M0 single-bubble renderer and its Wayland
//!   state machine (the spike's lane until the M2 switch retires it).
//! - [`scene`] — the M2 scene: every configured bubble on ONE
//!   surface, the purple gradient, the input-region modes, and the
//!   pointer drag lane — the product renderer the player drives.

pub mod bubble;
pub mod font;
pub mod protocol;
pub mod scene;
