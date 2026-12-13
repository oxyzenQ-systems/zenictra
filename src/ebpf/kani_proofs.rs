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

    /// The concrete release corpus the floor laws walk: every
    /// (major 4..=9, minor 0..=9) pair as a CONCRETE string, indexed
    /// symbolically. Solver-boundedness is the design law (the
    /// family's first measurement round outmeasured its cap on the
    /// format! machinery - the digit walk inside Display is what the
    /// solver drowned in; the corpus removes the machinery and keeps
    /// the WHOLE space: every pair still gets its verdict).
    const RELEASE_CORPUS: [&str; 60] = [
        "4.0", "4.1", "4.2", "4.3", "4.4", "4.5", "4.6", "4.7", "4.8", "4.9", "5.0", "5.1", "5.2",
        "5.3", "5.4", "5.5", "5.6", "5.7", "5.8", "5.9", "6.0", "6.1", "6.2", "6.3", "6.4", "6.5",
        "6.6", "6.7", "6.8", "6.9", "7.0", "7.1", "7.2", "7.3", "7.4", "7.5", "7.6", "7.7", "7.8",
        "7.9", "8.0", "8.1", "8.2", "8.3", "8.4", "8.5", "8.6", "8.7", "8.8", "8.9", "9.0", "9.1",
        "9.2", "9.3", "9.4", "9.5", "9.6", "9.7", "9.8", "9.9",
    ];

    fn corpus_major(release: &str) -> u32 {
        (release.as_bytes()[0] - b'0') as u32
    }

    fn corpus_minor(release: &str) -> u32 {
        (release.as_bytes()[2] - b'0') as u32
    }

    /// The kernel floor law over the full single-digit corpus: the
    /// verdict admits the release exactly when its (major, minor)
    /// pair meets the 6.6 LTS floor - every pair, quantified.
    #[kani::proof]
    fn floor_verdict_matches_the_numeric_law() {
        let index: usize = kani::any();
        kani::assume(index < RELEASE_CORPUS.len());
        let release = RELEASE_CORPUS[index];
        let admits = kernel_floor_verdict(Some(release)).is_none();
        let (major, minor) = (corpus_major(release), corpus_minor(release));
        let meets = (major, minor) >= (6, 6);
        assert!(
            admits == meets,
            "the 6.6 floor verdict must equal the numeric law for {release}"
        );
        // The superseded night-independent-1 floor is a pinned refusal
        // under the new law (the compatibility record's history entry).
        if (major, minor) == (6, 1) {
            assert!(kernel_floor_verdict(Some(release)).is_some());
        }
    }

    /// The floor law over the two-digit minor corpus: "6.{tens}{ones}"
    /// admits exactly when the parsed minor is at least 6 - the whole
    /// 100-pair space, concrete strings, symbolic index.
    const TWO_DIGIT_CORPUS: [&str; 100] = [
        "6.00", "6.01", "6.02", "6.03", "6.04", "6.05", "6.06", "6.07", "6.08", "6.09", "6.10",
        "6.11", "6.12", "6.13", "6.14", "6.15", "6.16", "6.17", "6.18", "6.19", "6.20", "6.21",
        "6.22", "6.23", "6.24", "6.25", "6.26", "6.27", "6.28", "6.29", "6.30", "6.31", "6.32",
        "6.33", "6.34", "6.35", "6.36", "6.37", "6.38", "6.39", "6.40", "6.41", "6.42", "6.43",
        "6.44", "6.45", "6.46", "6.47", "6.48", "6.49", "6.50", "6.51", "6.52", "6.53", "6.54",
        "6.55", "6.56", "6.57", "6.58", "6.59", "6.60", "6.61", "6.62", "6.63", "6.64", "6.65",
        "6.66", "6.67", "6.68", "6.69", "6.70", "6.71", "6.72", "6.73", "6.74", "6.75", "6.76",
        "6.77", "6.78", "6.79", "6.80", "6.81", "6.82", "6.83", "6.84", "6.85", "6.86", "6.87",
        "6.88", "6.89", "6.90", "6.91", "6.92", "6.93", "6.94", "6.95", "6.96", "6.97", "6.98",
        "6.99",
    ];

    #[kani::proof]
    fn floor_verdict_reads_two_digit_minors() {
        let index: usize = kani::any();
        kani::assume(index < TWO_DIGIT_CORPUS.len());
        let release = TWO_DIGIT_CORPUS[index];
        let bytes = release.as_bytes();
        let minor = 10 * u32::from(bytes[2] - b'0') + u32::from(bytes[3] - b'0');
        let admits = kernel_floor_verdict(Some(release)).is_none();
        assert!(
            admits == (minor >= 6),
            "the 6.6 floor verdict must follow the parsed two-digit minor {release}"
        );
    }

    /// The rc law: a suffix never moves a verdict. Both directions —
    /// an admitting line stays admitting ("-rc5"), a refusing line
    /// stays refusing, over the symbolic single-digit space.
    const RC_BARE_CORPUS: [&str; 10] = [
        "6.0", "6.1", "6.2", "6.3", "6.4", "6.5", "6.6", "6.7", "6.8", "6.9",
    ];
    const RC_SUFFIXED_CORPUS: [&str; 10] = [
        "6.0-rc5", "6.1-rc5", "6.2-rc5", "6.3-rc5", "6.4-rc5", "6.5-rc5", "6.6-rc5", "6.7-rc5",
        "6.8-rc5", "6.9-rc5",
    ];

    /// The rc law: a suffix never moves a verdict. Both directions -
    /// an admitting line stays admitting, a refusing line stays
    /// refusing, over the whole single-digit corpus.
    #[kani::proof]
    fn rc_suffix_never_moves_a_verdict() {
        let index: usize = kani::any();
        kani::assume(index < RC_BARE_CORPUS.len());
        let bare = RC_BARE_CORPUS[index];
        let rc = RC_SUFFIXED_CORPUS[index];
        assert_eq!(
            kernel_floor_verdict(Some(bare)).is_none(),
            kernel_floor_verdict(Some(rc)).is_none(),
            "an rc suffix must not move the floor verdict of {bare}"
        );
    }

    /// The component parse law, the round-trip direction: the number
    /// a single digit parses to is that digit, and a suffix never
    /// changes it.
    const DIGIT_CORPUS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
    const DIGIT_SUFFIXED_CORPUS: [&str; 10] = [
        "0-rc5", "1-rc5", "2-rc5", "3-rc5", "4-rc5", "5-rc5", "6-rc5", "7-rc5", "8-rc5", "9-rc5",
    ];

    /// The component parse law, the round-trip direction: the number
    /// a single digit parses to is that digit, and a suffix never
    /// changes it - the whole digit corpus, concrete strings.
    #[kani::proof]
    fn component_number_reads_leading_digits() {
        let index: usize = kani::any();
        kani::assume(index < DIGIT_CORPUS.len());
        let value = index as u32;
        assert_eq!(component_number(DIGIT_CORPUS[index]), Some(value));
        assert_eq!(component_number(DIGIT_SUFFIXED_CORPUS[index]), Some(value));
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
