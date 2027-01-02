// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The binary's self-knowledge (night-improve-14, the zelynic `info/`
//! concern): the build facts the version report leads with and the
//! Hinnant clock that stamps runtime log lines.
//!
//! - [`build`] — compile-time truth (version, commit, build label,
//!   build time), assembled by the `build.rs` stamp suite.
//! - [`clock`] — Howard Hinnant's `civil_from_days` runtime clock
//!   (ISO millis stamps), zero time crates in the dependency tree.
//! - [`identity`] — the canonical owner identity
//!   (night-critical-estate-2): every identity string defined once,
//!   the package facts read from the manifest's own environment.
//! - [`mark`] — the owner-mark record codec: the structured binary
//!   format of the embedded marker, shared with the build script.
//! - [`owner`] — the marker as THIS binary carries it, in the
//!   allocated ELF section `.oxyzenq.owner`, and its integrity state.
//! - [`signature`] — the masked provenance depth matrix
//!   (night-signature-advanced-1), retiring in this series.

pub mod build;
pub mod clock;
pub mod identity;
pub mod mark;
pub mod owner;
pub mod signature;
