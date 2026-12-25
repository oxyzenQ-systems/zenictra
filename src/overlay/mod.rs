// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The Wayland overlay lane — the layer-shell bubble and the
//! multi-bubble scene.
//!
//! The compositor-protocol problem, isolated from the kernel problem
//! on purpose (the milestone's own law): this module knows nothing
//! about eBPF, the control map, or the ring buffer. It renders on a
//! `zwlr_layer_shell_v1` surface (the protocol KDE Wayland ships, the
//! same lane the KDE panels use), `exclusive_zone(-1)`, keyboard
//! interactivity off, and — in play mode — an input region of the
//! bubbles' RING BANDS plus the console, so every click that is not
//! on a ring or the console passes through to whatever is below (the
//! region is emptied outright, and waited for, while a ring click is
//! replayed for the app below). The edit mode swaps the
//! region to the bubbles' own boxes (the whole output while one is
//! carried): the bubbles attach, carry, and drop, and the rest of the
//! desktop stays clickable — the overlay never blocks the session in
//! either mode.
//!
//! Layout:
//! - [`protocol`] — the generated `zwlr_layer_shell_v1` bindings (the
//!   vendored protocol XML lives in third_party/).
//! - [`font`] — the embedded 5x7 letter glyphs (lowercase a-z and
//!   uppercase A-Z, the lowercase table is what the bubbles render),
//!   no font dependency.
//! - [`scene`] — the scene: every configured bubble on ONE surface,
//!   the purple gradient, the input-region modes, and the pointer
//!   carry lane (a press selects, a press on the selected bubble
//!   attaches it under the implicit grab, the release after a move
//!   drops it) — the product renderer the player drives.
//! - [`pass_through`] — the replay lane's schedule, pure: the order
//!   the player talks to the compositor in when a ring click is
//!   replayed for the app below (the region applied empty before the
//!   press, restored before the release, the echo known by its
//!   stamp), pinned against a modelled compositor.

pub mod font;
pub mod pass_through;
pub mod protocol;
pub mod scene;
