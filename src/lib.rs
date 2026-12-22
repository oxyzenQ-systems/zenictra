// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! zenictra userspace library.
//!
//! The attach/on/off/detach lifecycle over the pinned eBPF objects
//! (see the project contract in README.md):
//!
//! - [`ebpf`] — the loader lane: the embedded tap, the pin
//!   discipline, and the wire contracts shared with the kernel side.
//! - [`commands`] — the CLI verbs, each printing its own summary.
//! - [`cli`] — the CLI shell: the clap definitions and brand
//!   styles, the UX bridge (the typo rescue, the canonical footer),
//!   the suggestion engine, and the version report: the brand header
//!   plus the build-facts body the `-V` surface leads with.
//! - [`info`] — the binary's self-knowledge: the build facts and the
//!   masked provenance depth matrix (night-signature-advanced-1).
//! - [`output`] — the color/lane system (errors, warnings, brand
//!   tiers), one palette, one gate per stream.
//! - [`config`] — the bubble configuration file: the hand-written
//!   TOML subset (the serde law), the validation bands, and the
//!   drag-save write-back.
//! - [`inject`] — the virtual pointer: the uinput device the
//!   ring replays and the arrow keys ride (tap and hold, absolute
//!   axes).
//! - [`mtouch`] — the virtual touchscreen: the uinput multitouch
//!   device every bubble presses with (zenictra-v3S — one touch
//!   slot per bubble, Linux MT protocol B).
//! - [`keys`] — the evdev letter table the player renders.
//! - [`settings`] — the ZXQ-77 settings store (zen.toml): the
//!   realtime settings the set-master drives, hash-verified
//!   (night-masterzen-2).
//!
//! The eBPF crate under ebpf/ compiles two of these modules
//! (`ebpf::args`, `ebpf::filter`) via `#[path]` — the single-source
//! discipline; those files stay pure core Rust for exactly that
//! reason.

pub mod cli;
pub mod commands;
pub mod config;
pub mod ebpf;
pub mod info;
pub mod inject;
pub mod keys;
pub mod mtouch;
pub mod output;
pub mod overlay;
pub mod settings;
