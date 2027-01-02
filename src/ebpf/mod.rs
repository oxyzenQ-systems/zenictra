// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The eBPF lane: the tap loader, the pin discipline, and the wire
//! contracts shared with the kernel side.
//!
//! Layout (the zylaxion lineage's module law):
//! - [`args`] / [`filter`] / [`ring`] — the single-source files the
//!   ebpf crate `#[path]`-includes and the test tree pins (the
//!   ring's own arithmetic is the zero-drop law's construction,
//!   night-frontier-Z1).
//! - [`pin`] — pin path constants + presence/cleanup helpers.
//! - [`embedded`] — aligned embedding of the tap object.
//! - [`bpf_syscall`] — the raw-syscall fentry link lane.
//! - [`loader`] — the attach orchestration and the wire vocabulary.
//! - [`attest`] — the attestation core: the loaded tap object's
//!   SHA-256 and the local log the attach lane writes (the kernel's
//!   admission seal per attach, read back by the proof seat).

pub mod args;
pub mod attest;
pub mod bpf_syscall;
pub mod embedded;
pub mod filter;
pub mod floor;
pub mod loader;
pub mod pin;
pub mod ring;

// The Kani lane's harnesses (night-independent-3, the proven-laws
// move): the pure laws quantified in
// .github/workflows/kani.yml. cfg(kani) keeps them invisible to
// every build, test, and lint lane — the harnesses compile under
// the verifier only, exactly like the zylaxion lineage's shape.
#[cfg(kani)]
mod kani_proofs;
