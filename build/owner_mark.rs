// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The owner-mark writer (night-critical-estate-2): the build
//! script's half of the embedded owner marker.
//!
//! Assembles the record from the canonical identity (the shared
//! `identity` module, included below through a `#[path]` module so
//! the build script and the crate read ONE definition), the commit
//! stamp the build already resolved, the build label, and the cargo
//! target triple; encodes it with the shared codec (`mark`, the
//! same `#[path]` inclusion) and writes it to `OUT_DIR/owner-mark.bin`
//! for the crate to embed. The writer and the reader can never
//! disagree about the layout: they are the same two files.

/// The canonical identity — the crate's own `src/info/identity.rs`.
/// The build script uses the writer's half of the shared files;
/// the reader's half (the decoder, the drift guards) is the
/// crate's, so unused items are expected here and allowed.
#[path = "../src/info/identity.rs"]
#[allow(dead_code)]
mod identity;

/// The record codec — the crate's own `src/info/mark.rs`.
#[path = "../src/info/mark.rs"]
#[allow(dead_code)]
mod mark;

use std::path::Path;

/// Write the owner-mark record into `OUT_DIR`. Panics on a write
/// failure — a build that cannot embed its own identity must not
/// produce a binary that reports one.
pub(super) fn write_owner_mark(
    out_dir: &Path,
    commit: &str,
    target: &str,
    stamped_label: Option<&str>,
) {
    let fields = mark::MarkFields::canonical(
        identity::build_label_from(target, stamped_label),
        commit.to_string(),
        target.to_string(),
    );
    let bytes = mark::encode(&fields);
    let dst = out_dir.join("owner-mark.bin");
    std::fs::write(&dst, &bytes)
        .unwrap_or_else(|e| panic!("failed to write the owner mark {}: {e}", dst.display()));
}
