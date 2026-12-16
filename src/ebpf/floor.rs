// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The kernel floor's pure parse lane (night-independent-3): the
//! 6.6 LTS verdict over the release string, as a STANDALONE module -
//! std-only, imports nothing from the crate, so the verifier lane
//! compiles these bytes alone (the zylaxion gain.rs extraction's own
//! shape: a law the proofs verify must be a law the datapath runs,
//! and a law the datapath runs must be a law the proofs can AFFORD
//! to compile). The loader wraps these verdicts into its own
//! refusal vocabulary; the unit suite pins both sides; the Kani
//! harnesses quantify the boundary corpus here.

/// The floor verdict, classified: `TooOld` borrows the release the
/// kernel named; `Unverifiable` covers the unreadable-release shape
/// (the safe direction refuses). The borrow is the verifier lane's
/// own contract: every byte the verdict carries rides the CALLER's
/// release string, so the bounded-model checker reasons about zero
/// heap allocations on the whole path (the live measurement: the
/// `to_string()` per return path was the floor legs' twelve-minute
/// wall - allocation reasoning with a symbolic index is what the
/// solver suffocated on, after the corpus, the flattening, and the
/// compile cache had all landed).
#[derive(Debug)]
pub enum FloorVerdict<'a> {
    TooOld { release: &'a str },
    Unverifiable { detail: &'a str },
}

/// The 6.6 floor verdict (the night-independent-3 law): `Some`
/// when the kernel is too old or the release is unreadable, `None`
/// when the floor holds. Each version component reads by its
/// leading digits, so a git-built rc release ("6.13-rc5" - the
/// two-part shape the merge window builds) gets the verdict of its
/// line instead of a bogus below-floor refusal; a digit-free
/// component still refuses, the safe direction.
pub fn kernel_floor_verdict(release: Option<&str>) -> Option<FloorVerdict<'_>> {
    let Some(release) = release else {
        return Some(FloorVerdict::Unverifiable {
            detail: "kernel release is not readable from /proc/sys/kernel/osrelease - the \
                     6.6 floor cannot be verified",
        });
    };
    // The manual scan (the verifier lane's own lesson, landed in the
    // datapath: the ITERATOR ADAPTERS are the memory bombs - position(),
    // for-in over bytes, the trait machinery under them - and while
    // loops over raw indices are what the pointer model carries; the
    // zylaxion scans are while loops, and now these are too). The
    // FIRST dot splits major from minor; the minor reads its leading
    // digits and stops - "6.13.5-generic" parses 13, "6.13-rc5"
    // parses 13, the shapes the unit suite pins.
    let bytes = release.as_bytes();
    let mut dot: Option<usize> = None;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'.' {
            dot = Some(i);
            break;
        }
        i += 1;
    }
    let Some(dot) = dot else {
        return Some(FloorVerdict::TooOld { release });
    };
    let major = component_number(&release[..dot]);
    let minor = component_number(&release[dot + 1..]);
    let (Some(major), Some(minor)) = (major, minor) else {
        return Some(FloorVerdict::TooOld { release });
    };
    if (major, minor) < (6, 6) {
        return Some(FloorVerdict::TooOld { release });
    }
    None
}

/// The numeric prefix of one dot-separated release component: the
/// leading ASCII digits, so "13-rc5" reads 13 the same way "13" does -
/// a suffix never changes the verdict. An empty or digit-free
/// component is not a kernel version and answers `None` (the refusal
/// lane); a component whose digits overflow u32 answers `None` too
/// (the parse lane's own safe direction). `pub` for the verifier
/// lane: the Kani harnesses prove the parse law over the boundary
/// corpus (the unit suite pins it by sample).
pub fn component_number(component: &str) -> Option<u32> {
    let bytes = component.as_bytes();
    let mut value: u32 = 0;
    let mut digits = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        let byte = bytes[i];
        if !byte.is_ascii_digit() {
            break;
        }
        value = value.checked_mul(10)?.checked_add(u32::from(byte - b'0'))?;
        digits += 1;
        i += 1;
    }
    if digits == 0 {
        return None;
    }
    Some(value)
}
