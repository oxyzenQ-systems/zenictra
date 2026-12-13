// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The eBPF lane: the tap loader, the pin discipline, and the wire
//! contracts shared with the kernel side.
//!
//! Layout (the zylaxion lineage's module law):
//! - [`args`] / [`filter`] — the single-source files the ebpf crate
//!   `#[path]`-includes and the test tree pins.
//! - [`pin`] — pin path constants + presence/cleanup helpers.
//! - [`embedded`] — aligned embedding of the tap object.
//! - [`bpf_syscall`] — the raw-syscall fentry link lane.
//! - [`loader`] — the attach orchestration and the wire vocabulary.

pub mod args;
pub mod bpf_syscall;
pub mod embedded;
pub mod filter;
pub mod loader;
pub mod pin;
