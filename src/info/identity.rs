// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The canonical owner identity (night-critical-estate-2, the oQs
//! provenance standard's single-source law): every identity string
//! the binary and its embedded owner mark carry is defined HERE, once.
//!
//! The package facts (name, version, description, repository, license,
//! authors) are read from `Cargo.toml` through cargo's own
//! `CARGO_PKG_*` compile-time environment, so the registry-facing
//! manifest and the binary can never disagree. The two facts the
//! manifest does not carry — the publisher and the copyright line —
//! are the hand-maintained constants below, each drift-guarded by a
//! unit test against the manifest facts they must agree with.
//!
//! This file is compiled TWICE on purpose: the crate includes it as
//! `info::identity`, and the build script includes the same file
//! through a `#[path]` module to assemble the owner-mark record. It
//! therefore depends on nothing but core Rust and the compile-time
//! environment — no `crate::` paths, no runtime modules.

/// The project name — the crate name cargo resolves.
pub const PROJECT: &str = env!("CARGO_PKG_NAME");

/// The crate version this binary was cut from (the `-V` header).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The one-line description (the tagline under the version header,
/// the same string a `cargo search` shows).
pub const DESCRIPTION: &str = env!("CARGO_PKG_DESCRIPTION");

/// The canonical source repository URL.
pub const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

/// The SPDX license expression — both doors in one string, the
/// exact bytes every source header and the manifest carry.
pub const LICENSE_SPDX: &str = env!("CARGO_PKG_LICENSE");

/// The authors field as the manifest declares it (`Name <email>`
/// entries, colon-separated). Only the display name is ever shown;
/// the address stays out of the binary's identity surfaces.
const PKG_AUTHORS: &str = env!("CARGO_PKG_AUTHORS");

/// The publisher — the organization that owns the canonical
/// repository. The unit test pins it to the owner segment of
/// [`REPOSITORY`], so the two cannot drift apart.
pub const PUBLISHER: &str = "oxyzenQ-systems";

/// The copyright line — the Linux-kernel and rustc convention (no
/// colon after the word), the year range naming the first and the
/// current year of the holder's claim. The trailing year moves when
/// a release lands in a new calendar year; the range never loses
/// its first year. The `-V` report and the owner mark both render
/// this exact string.
pub const COPYRIGHT_LINE: &str = "Copyright (c) 2025-2027 rezky_nightky (oxyzenQ)";

/// The copyright VALUE for the version report's row: the masterclass
/// line without its `Copyright ` prefix — derived, never maintained
/// twice, so the report's final row and the embedded record's
/// copyright field cannot drift apart.
#[must_use]
pub fn copyright_value() -> &'static str {
    COPYRIGHT_LINE
        .strip_prefix("Copyright ")
        .expect("COPYRIGHT_LINE keeps the masterclass Copyright prefix")
}

/// The author's display name: the first manifest author with the
/// `<email>` bracketed address stripped (`rezky_nightky (oxyzenQ)`
/// from `rezky_nightky (oxyzenQ) <oxyzenQ@proton.me>`). The whole
/// entry renders when no bracket is present, so the function stays
/// total.
#[must_use]
pub fn author_display() -> &'static str {
    author_display_of(PKG_AUTHORS)
}

/// The pure half of [`author_display`], over any authors field.
#[must_use]
pub fn author_display_of(pkg_authors: &str) -> &str {
    let first = pkg_authors.split(':').next().unwrap_or(pkg_authors).trim();
    match first.find('<') {
        Some(at) => first[..at].trim_end(),
        None => first,
    }
}

/// The owner segment of a repository URL (`oxyzenQ-systems` from
/// `https://github.com/oxyzenQ-systems/zenictra`): the second
/// path component. `None` when the URL has no such segment.
#[must_use]
pub fn repository_owner(repository: &str) -> Option<&str> {
    let path = repository.split("://").nth(1).unwrap_or(repository);
    let path = path.strip_prefix("www.").unwrap_or(path);
    let mut segments = path.split('/');
    let _host = segments.next()?;
    segments.next().filter(|owner| !owner.is_empty())
}

/// The canonical build label from a cargo target triple and the
/// label the environment stamped, when it stamped one. The grammar
/// is the label lane's own: a non-empty stamp is the label verbatim
/// (the release matrix's `pro-<platform>` and the aliases'
/// `local-pro-<shape>` both arrive this way); without a stamp the
/// label is the `local-<os>-<arch>-<libc>` shape derived from the
/// triple — a build that carried no stamp was compiled on this
/// machine, and the label says so.
///
/// The crate's own `info::build::build_string` derives the same
/// fallback from `cfg` facts at compile time; a unit test pins the
/// two implementations to the same answer for the host target, so
/// the duplication cannot drift silently.
#[must_use]
pub fn build_label_from(target: &str, stamp: Option<&str>) -> String {
    if let Some(label) = stamp.filter(|label| !label.is_empty()) {
        return label.to_string();
    }
    let mut parts = target.split('-');
    let arch = match parts.next().unwrap_or(target) {
        "x86_64" => "amd64",
        "aarch64" => "aarch64",
        other => other,
    };
    let os = parts.nth(1).unwrap_or("unknown");
    let env = parts.next().unwrap_or("");
    let libc = match env {
        "gnu" => "-gnu",
        "musl" => "-musl",
        _ => "",
    };
    format!("local-{os}-{arch}{libc}")
}

#[cfg(test)]
#[path = "../../test/info/identity_tests.rs"]
mod tests;
