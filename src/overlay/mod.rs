// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The Wayland overlay lane — the layer-shell bubble.
//!
//! The compositor-protocol problem, isolated from the kernel problem
//! on purpose (the milestone's own law): this module knows nothing
//! about eBPF, the control map, or the ring buffer. It renders one
//! bubble — a filled circle with a ring border and a letter — on a
//! `zwlr_layer_shell_v1` surface (the protocol KDE Wayland ships, the
//! same lane the KDE panels use), anchored with a margin,
//! `exclusive_zone(-1)`, keyboard interactivity off, and an EMPTY
//! input region so clicks pass through to whatever is below.
//!
//! Layout:
//! - [`protocol`] — the generated `zwlr_layer_shell_v1` bindings (the
//!   vendored protocol XML lives in third_party/).
//! - [`font`] — the embedded 5x7 letter glyphs (A-Z), no font
//!   dependency.
//! - [`bubble`] — the renderer and the Wayland state machine, plus
//!   the [`bubble::Bubble`] handle the spike and the player drive.

pub mod bubble;
pub mod font;
pub mod protocol;
