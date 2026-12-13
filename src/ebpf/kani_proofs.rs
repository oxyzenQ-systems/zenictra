// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! night-independent-3, the proven-laws lane: bounded model checking
//! over the pure laws the tap and the overlay ride. Each harness
//! quantifies over the WHOLE reachable input space of one law — not a
//! sample, the space — and the solver proves the invariant, not a
//! test's coverage. The unit tests sample; this lane quantifies.
//!
//! The laws the lane proves:
//!
//! - the kernel floor law: `kernel_floor_verdict` admits exactly the
//!   (major, minor) releases that meet the 6.6 LTS floor, and an rc
//!   suffix never moves a verdict;
//! - the component parse law: `component_number` reads leading
//!   digits, and a suffix never changes the number;
//! - the observation-domain law: `is_observed_key` is exactly the
//!   written domain (three evdev letter rows plus F8), nothing more;
//! - the drift law: the filter's domain and the keys table agree —
//!   every observed keycode names a letter and every letter renders;
//! - the glyph law: every letter glyph stays inside the 5-bit row
//!   domain, is non-empty, and case folds to one shape.
//!
//! The harnesses run under `cargo kani` (.github/workflows/kani.yml);
//! they compile under nothing else — `cfg(kani)` keeps them invisible
//! to every build, test, and lint lane. The build.rs staging the
//! verifier compiles is the same one every lane runs, so the kani job
//! carries the same eBPF bootstrap the ci.yml lanes do.
//!
//! Solver-boundedness (the zylaxion string lesson, applied): every
//! symbolic string this lane walks is a one- or two-digit release
//! component, so the Display digit walk the verifier unrolls stays
//! inside seconds-scale measurement; no harness hands the solver an
//! unbounded string.

#[cfg(kani)]
mod proofs {
    use crate::ebpf::filter::{KEY_F8, is_letter, is_observed_key};
    use crate::ebpf::loader::{component_number, kernel_floor_verdict};
    use crate::keys::letter_for_keycode;
    use crate::overlay::font::{GLYPH_H, GLYPH_W, glyph};

    /// The row constants of the written observation domain — the
    /// doc-table the drift law pins the compiled predicate against.
    const ROW_TOP: (u32, u32) = (16, 25);
    const ROW_HOME: (u32, u32) = (30, 38);
    const ROW_BOTTOM: (u32, u32) = (44, 50);

    fn in_written_domain(code: u32) -> bool {
        (ROW_TOP.0..=ROW_TOP.1).contains(&code)
            || (ROW_HOME.0..=ROW_HOME.1).contains(&code)
            || (ROW_BOTTOM.0..=ROW_BOTTOM.1).contains(&code)
            || code == KEY_F8
    }

    /// The kernel floor law over the full single-digit space: the
    /// verdict admits the release exactly when its (major, minor)
    /// pair meets the 6.6 LTS floor. The major walks 4..=9 (below,
    /// at, and above the floor), the minor walks every digit.
    #[kani::proof]
    fn floor_verdict_matches_the_numeric_law() {
        let major_digit: char = kani::any();
        let minor_digit: char = kani::any();
        kani::assume(('4'..='9').contains(&major_digit));
        kani::assume(('0'..='9').contains(&minor_digit));
        let release = format!("{major_digit}.{minor_digit}");
        let admits = kernel_floor_verdict(Some(&release)).is_none();
        let meets = major_digit > '6' || (major_digit == '6' && minor_digit >= '6');
        assert!(
            admits == meets,
            "the 6.6 floor verdict must equal the numeric law for {release}"
        );
        // The superseded night-independent-1 floor is a pinned refusal
        // under the new law (the compatibility record's history entry).
        if major_digit == '6' && minor_digit == '1' {
            assert!(kernel_floor_verdict(Some(&release)).is_some());
        }
    }

    /// The floor law over the two-digit minor space: "6.{c}{d}" admits
    /// exactly when 10*(c - '0') + (d - '0') is at least 6 — the first
    /// LTS-level boundary case (6.06 and below refuse, 6.06's first
    /// two-digit line admits).
    #[kani::proof]
    fn floor_verdict_reads_two_digit_minors() {
        let tens: char = kani::any();
        let ones: char = kani::any();
        kani::assume(('0'..='9').contains(&tens));
        kani::assume(('0'..='9').contains(&ones));
        let minor = 10 * (tens as u32 - '0' as u32) + (ones as u32 - '0' as u32);
        let release = format!("6.{tens}{ones}");
        let admits = kernel_floor_verdict(Some(&release)).is_none();
        assert!(
            admits == (minor >= 6),
            "the 6.6 floor verdict must follow the parsed two-digit minor {release}"
        );
    }

    /// The rc law: a suffix never moves a verdict. Both directions —
    /// an admitting line stays admitting ("-rc5"), a refusing line
    /// stays refusing, over the symbolic single-digit space.
    #[kani::proof]
    fn rc_suffix_never_moves_a_verdict() {
        let minor: char = kani::any();
        kani::assume(('0'..='9').contains(&minor));
        let bare = format!("6.{minor}");
        let rc = format!("{bare}-rc5");
        assert_eq!(
            kernel_floor_verdict(Some(&bare)).is_none(),
            kernel_floor_verdict(Some(&rc)).is_none(),
            "an rc suffix must not move the floor verdict of {bare}"
        );
    }

    /// The component parse law, the round-trip direction: the number
    /// a single digit parses to is that digit, and a suffix never
    /// changes it.
    #[kani::proof]
    fn component_number_reads_leading_digits() {
        let digit: char = kani::any();
        kani::assume(('0'..='9').contains(&digit));
        let value = digit as u32 - '0' as u32;
        let bare = digit.to_string();
        let suffixed = format!("{bare}-rc5");
        assert_eq!(component_number(&bare), Some(value));
        assert_eq!(component_number(&suffixed), Some(value));
    }

    /// The observation-domain law: the compiled predicate
    /// (`is_observed_key`) is EXACTLY the written domain — the three
    /// evdev letter rows plus F8. A drift on any of the 2^32 keycodes
    /// is a red verifier run, not a missed test.
    #[kani::proof]
    fn the_observation_domain_is_exactly_the_written_domain() {
        let code: u32 = kani::any();
        let in_letter_rows = (ROW_TOP.0..=ROW_TOP.1).contains(&code)
            || (ROW_HOME.0..=ROW_HOME.1).contains(&code)
            || (ROW_BOTTOM.0..=ROW_BOTTOM.1).contains(&code);
        // The letters are the three rows and nothing else; F8 is not a
        // letter (the keys table answers None for it), and the observed
        // domain is the letters plus F8, exactly.
        assert_eq!(is_letter(code), in_letter_rows);
        assert_eq!(is_observed_key(code), in_letter_rows || code == KEY_F8);
        assert!(!is_letter(KEY_F8));
    }

    /// The drift law: the filter's domain and the keys table agree.
    /// For every keycode the filter admits, the keys table names a
    /// letter A-Z whose glyph renders; for F8 the table answers None
    /// by contract (it is not a letter; the player owns its meaning).
    #[kani::proof]
    fn the_filter_and_the_keys_table_cannot_drift() {
        let code: u32 = kani::any();
        kani::assume(is_observed_key(code));
        if code == KEY_F8 {
            assert!(letter_for_keycode(code).is_none());
        } else {
            let letter = letter_for_keycode(code);
            assert!(letter.is_some(), "the keys table lost keycode {code}");
            let letter = letter.unwrap();
            assert!(
                ('A'..='Z').contains(&letter.to_ascii_uppercase()),
                "keycode {code} maps outside A-Z"
            );
            assert!(glyph(letter).is_some(), "letter {letter} does not render");
        }
    }

    /// The glyph law: every uppercase letter renders a non-empty
    /// glyph whose rows stay inside the 5-bit row domain, the row
    /// count is the documented GLYPH_H, and the width constant
    /// carries the 5-bit contract the renderer shifts by.
    #[kani::proof]
    fn every_letter_glyph_stays_in_the_row_domain() {
        let index: u8 = kani::any();
        kani::assume(index < 26);
        let letter = (b'A' + index) as char;
        let rows = glyph(letter).expect("every A-Z letter renders");
        assert_eq!(rows.len(), GLYPH_H as usize);
        let mut non_empty = false;
        for row in rows {
            assert!(
                row < (1u8 << GLYPH_W),
                "a glyph row escaped the 5-bit domain"
            );
            if row != 0 {
                non_empty = true;
            }
        }
        assert!(non_empty, "a letter glyph rendered empty");
    }

    /// The case-fold law: lowercase and uppercase fold to ONE glyph —
    /// the renderer never carries two letter shapes per letter.
    #[kani::proof]
    fn case_folds_to_one_glyph_shape() {
        let index: u8 = kani::any();
        kani::assume(index < 26);
        let upper = (b'A' + index) as char;
        let lower = (b'a' + index) as char;
        assert_eq!(glyph(upper), glyph(lower));
    }
}
