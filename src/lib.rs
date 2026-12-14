// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! zenictra userspace library.
//!
//! The attach/on/off/detach lifecycle over the pinned eBPF objects
//! (see the project contract in README.md):
//!
//! - [`ebpf`] — the loader lane: the embedded tap, the pin
//!   discipline, and the wire contracts shared with the kernel side.
//! - [`commands`] — the CLI verbs, each printing its own summary.
//! - [`config`] — the bubble configuration file: the hand-written
//!   TOML subset (the serde law), the validation bands, and the
//!   drag-save write-back.
//! - [`inject`] — the virtual pointer: the uinput device the
//!   bubbles click with (tap and hold, absolute axes).
//! - [`keys`] — the evdev letter table the player renders.
//!
//! The eBPF crate under ebpf/ compiles two of these modules
//! (`ebpf::args`, `ebpf::filter`) via `#[path]` — the single-source
//! discipline; those files stay pure core Rust for exactly that
//! reason.

pub mod commands;
pub mod config;
pub mod ebpf;
pub mod inject;
pub mod keys;
pub mod overlay;
