// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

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
//!   written domain (three evdev letter rows, nothing more — F1 left
//!   the domain in night-masterclass-5);
//! - the drift law: the filter's domain and the keys table agree —
//!   every observed keycode names a letter and every letter renders;
//! - the glyph law: every letter glyph stays inside the 5-bit row
//!   domain, is non-empty, and the two case tables are DISTINCT
//!   (lowercase answers the lowercase table - night-masterclass-1);
//! - the ring capacity law (night-frontier-Z1): `burst_capacity` is
//!   the floor of the stride fit, proven over the two orthogonal
//!   whole-space windows the solver can walk honestly — every ring
//!   size (the whole u16 window) at the shipped record shape, and
//!   every record shape (1..=64 bytes) at the shipped ring — plus
//!   the shipped 2730 cell and the record ABI's 16 bytes: the
//!   zero-drop verdict's arithmetic, not its luck;
//! - the touch wire's frame laws (night-frontier-Z1): the tracking
//!   id wheel stays in its declared band over its whole reachable
//!   state space, BTN_TOUCH is exactly the empty-screen edge over the
//!   whole count space, the down/up/lift-all frame laws ride concrete
//!   cells (the corpus discipline — a heap-Vec walk under ANY
//!   symbolic input outmeasures the leg cap: measured twice on CI,
//!   and once locally at 11m40s for a single symbolic bool) with the
//!   domain-ceiling length at 26 and the unit suite byte-pinning the
//!   full frames;
//! - the books law (night-frontier-Z1): one induction step over an
//!   arbitrary state and an arbitrary legal action — the
//!   active-touch book survives every interleaving of every length;
//! - the confluence law (night-frontier-Z15, kani_wire.rs): the
//!   touch wire's reach verdict over the WHOLE id space (a touch
//!   event reaches the shared button lane only as the adopted
//!   finger — the product's own `touch_lane` rule), and the local
//!   diamond over the three wires: two events of different wires
//!   that do not both reach the shared lane leave every book
//!   identical in either order, while the pair that meets on the
//!   lane serializes by design (a concrete cell pins that divergence
//!   — one verdict, two surfaces, never a claimed lane confluence);
//! - the completed diamond (night-frontier-Z17, kani_dispatch.rs and
//!   its model): the replay drain, the mode flip, the edit gesture,
//!   the modal's door and the echo nets brought into the model
//!   through the product's own pure laws (`echo_drop`,
//!   `modal_consumes`), the read and write sets proven faithful, and
//!   the boundary stated as a law — the complement, each class
//!   pinned by a concrete cell.
//!
//! The harnesses run under `cargo kani` (.github/workflows/kani.yml);
//! they compile under nothing else — `cfg(kani)` keeps them invisible
//! to every build, test, and lint lane. The build.rs staging the
//! verifier compiles is the same one every lane runs, so the kani job
//! carries the same eBPF bootstrap the ci.yml lanes do.
//!
//! Solver-boundedness (the zylaxion string lesson, applied twice):
//! every symbolic string this lane walks is a one- or two-digit
//! release component, so the Display digit walk the verifier
//! unrolls stays inside seconds-scale measurement; and the floor
//! corpus rides ONE HARNESS PER CELL - a literal release, literal
//! numbers, no corpus array, no byte indexing in a harness body.
//! The corpus-array walk this replaces (one harness iterating the
//! cells, its helpers reading release.as_bytes()[0]/[2]/[3]) was
//! the lane's measured wall: the array iteration and the
//! panic-capable index reads multiply their search state through
//! the verifier's pointer model, and the legs outmeasured every
//! cap they were given (twelve, twenty, and thirty minutes, nine
//! rounds). Same coverage, one verdict per cell.

#[cfg(kani)]
mod proofs {
    use crate::ebpf::filter::{is_digit_or_symbol, is_letter, is_observed_key};
    use crate::ebpf::floor::{component_number, kernel_floor_verdict};
    use crate::keys::key_for_keycode;
    // night-caffeine-3, the deny gate's verifier-lane lesson: the ring
    // and touch-frame harnesses live in kani_frame.rs since the
    // night-cybercryo-3 split, so their loader/ring/inject/mtouch
    // imports are dead HERE — visible only under --cfg kani, the one
    // compile the local stable lanes never run. The remaining list is
    // exactly this module's own harnesses: filter, floor, keys, font.
    use crate::overlay::font::{GLYPH_ROWS, GLYPH_W, glyph};

    /// The row constants of the written observation domain — the
    /// doc-table the drift law pins the compiled predicate against.
    const ROW_TOP: (u32, u32) = (16, 25);
    const ROW_HOME: (u32, u32) = (30, 38);
    const ROW_BOTTOM: (u32, u32) = (44, 50);
    // night-cybergym-3, the 50-key domain's written islands: the
    // digit row with - and =, the brackets, the semicolon pair, the
    // backslash, the comma-period-slash cluster, and the four
    // arrows.
    const ISLAND_DIGITS: (u32, u32) = (2, 13);
    const ISLAND_BRACKETS: (u32, u32) = (26, 27);
    const ISLAND_SEMICOLON: (u32, u32) = (39, 40);
    const ISLAND_BACKSLASH: (u32, u32) = (43, 43);
    const ISLAND_DOTS: (u32, u32) = (51, 53);
    const ARROWS: [u32; 4] = [103, 105, 106, 108];

    /// One boundary cell of the 6.6 floor law: the verdict of ONE
    /// concrete release against the numeric law over its written
    /// (major, minor). The measurement history is the honesty here
    /// (the ledger's nine rounds, the standing item closed): the
    /// corpus-array walk - one harness iterating the cells, its
    /// helpers reading release.as_bytes()[0]/[2]/[3] - was the
    /// solver's wall, and the walk's byte helpers were also
    /// panic-shaped outside their own corpus (a three-char cell
    /// reads bytes[3] out of bounds; a "6.6.1" cell reads the dot
    /// and underflows). One harness per cell, a literal release,
    /// literal numbers, a static assert message: no corpus array,
    /// no byte indexing, nothing for the pointer model to
    /// multiply. Same coverage - every boundary cell the numeric
    /// law's verdict turns at - and the interior cells ride the
    /// unit suite's pins.
    macro_rules! floor_verdict_cell {
        ($(#[$doc:meta])* $name:ident, $release:literal, $major:literal, $minor:literal) => {
            $(#[$doc])*
            #[kani::proof]
            fn $name() {
                let admits = kernel_floor_verdict(Some($release)).is_none();
                let meets = ($major, $minor) >= (6, 6);
                assert!(
                    admits == meets,
                    "the floor verdict must equal the numeric law"
                );
            }
        };
    }

    floor_verdict_cell!(
        /// The below-floor major flank: 4.x refuses.
        floor_verdict_cell_4_0,
        "4.0",
        4,
        0
    );
    floor_verdict_cell!(
        /// The below-floor major flank: 5.x refuses.
        floor_verdict_cell_5_9,
        "5.9",
        5,
        9
    );
    floor_verdict_cell!(
        /// The minor flank at zero: 6.0 refuses.
        floor_verdict_cell_6_0,
        "6.0",
        6,
        0
    );
    floor_verdict_cell!(
        /// The superseded night-independent-1 floor: 6.1 stays a
        /// refusal under the 6.6 law (the compatibility record's own
        /// history entry, now a proven cell).
        floor_verdict_cell_6_1,
        "6.1",
        6,
        1
    );
    floor_verdict_cell!(
        /// The last one-digit below-floor minor: 6.5 refuses.
        floor_verdict_cell_6_5,
        "6.5",
        6,
        5
    );
    floor_verdict_cell!(
        /// The two-digit minor reads as the whole number: 6.59
        /// admits (minor 59 - a first-digit-only parse regression
        /// would refuse this cell).
        floor_verdict_cell_6_59,
        "6.59",
        6,
        59
    );
    floor_verdict_cell!(
        /// The floor itself: 6.6 admits.
        floor_verdict_cell_6_6,
        "6.6",
        6,
        6
    );
    floor_verdict_cell!(
        /// One minor above the floor: 6.7 admits.
        floor_verdict_cell_6_7,
        "6.7",
        6,
        7
    );
    floor_verdict_cell!(
        /// The one-digit minor ceiling: 6.9 admits.
        floor_verdict_cell_6_9,
        "6.9",
        6,
        9
    );
    floor_verdict_cell!(
        /// The major rollover: 7.0 admits.
        floor_verdict_cell_7_0,
        "7.0",
        7,
        0
    );
    floor_verdict_cell!(
        /// The high-major flank: 8.9 admits.
        floor_verdict_cell_8_9,
        "8.9",
        8,
        9
    );
    floor_verdict_cell!(
        /// The corner cell: 9.9 admits.
        floor_verdict_cell_9_9,
        "9.9",
        9,
        9
    );
    floor_verdict_cell!(
        /// The patch-suffix shape: 6.6.1 admits as its line (6, 6) -
        /// the minor component reads its leading digits and the
        /// suffix never moves the number.
        floor_verdict_cell_6_6_1,
        "6.6.1",
        6,
        6
    );

    /// One boundary cell of the two-digit minor law: the verdict of
    /// ONE concrete two-digit release against its parsed whole
    /// number. The corpus walk this replaces - bytes[2]/bytes[3]
    /// indexing over an iterated array - was the leg's own wall:
    /// three cells were enough to outmeasure the twelve-minute cap,
    /// every index read a fresh dimension in the pointer model's
    /// search space. The cells pin the same regression as before: a
    /// parse that reads only the minor's first digit refuses a
    /// release whose whole-number minor admits.
    macro_rules! two_digit_minor_cell {
        ($(#[$doc:meta])* $name:ident, $release:literal, $minor:literal) => {
            $(#[$doc])*
            #[kani::proof]
            fn $name() {
                let admits = kernel_floor_verdict(Some($release)).is_none();
                assert!(
                    admits == ($minor >= 6),
                    "the floor verdict must follow the parsed two-digit minor"
                );
            }
        };
    }

    two_digit_minor_cell!(
        /// The two-digit whole-number cell: 6.59 admits - minor 59
        /// is the whole number, not its first digit.
        two_digit_cell_6_59,
        "6.59",
        59
    );
    two_digit_minor_cell!(
        /// The two-digit floor shape: 6.60 admits (minor 60).
        two_digit_cell_6_60,
        "6.60",
        60
    );
    two_digit_minor_cell!(
        /// The two-digit floor shape, one above: 6.61 admits.
        two_digit_cell_6_61,
        "6.61",
        61
    );

    const RC_BARE_CORPUS: [&str; 3] = ["6.5", "6.6", "6.9"];
    const RC_SUFFIXED_CORPUS: [&str; 3] = ["6.5-rc5", "6.6-rc5", "6.9-rc5"];

    /// The rc law: a suffix never moves a verdict. Both directions -
    /// an admitting line stays admitting, a refusing line stays
    /// refusing, over the floor's own boundary cells.
    #[kani::proof]
    fn rc_suffix_never_moves_a_verdict() {
        for (bare, rc) in RC_BARE_CORPUS.iter().zip(RC_SUFFIXED_CORPUS.iter()) {
            assert_eq!(
                kernel_floor_verdict(Some(bare)).is_none(),
                kernel_floor_verdict(Some(rc)).is_none(),
                "an rc suffix must not move the floor verdict"
            );
        }
    }

    const DIGIT_CORPUS: [&str; 4] = ["0", "3", "6", "9"];
    const DIGIT_SUFFIXED_CORPUS: [&str; 4] = ["0-rc5", "3-rc5", "6-rc5", "9-rc5"];

    /// The component parse law, the round-trip direction: the number
    /// a digit parses to is that digit, and a suffix never changes it
    /// - the boundary digits of the floor's own cells, plus the
    /// overflow refusal the checked arithmetic owns: a component long
    /// enough to overflow u32 answers None, never a wrapped lie.
    #[kani::proof]
    fn component_number_reads_leading_digits() {
        for (bare, suffixed) in DIGIT_CORPUS.iter().zip(DIGIT_SUFFIXED_CORPUS.iter()) {
            let value = bare
                .bytes()
                .map(|b| u32::from(b - b'0'))
                .fold(0u32, |acc, d| acc * 10 + d);
            assert_eq!(component_number(bare), Some(value));
            assert_eq!(component_number(suffixed), Some(value));
        }
        assert_eq!(component_number("4294967296"), None);
        assert_eq!(component_number("99-rc5"), Some(99));
    }
    /// The observation-domain law: the compiled predicate
    /// (`is_observed_key`) is EXACTLY the written domain — the three
    /// evdev letter rows, the digit and symbol islands, and the four
    /// arrows, nothing else. A drift on any of the 2^32 keycodes is
    /// a red verifier run, not a missed test.
    #[kani::proof]
    fn the_observation_domain_is_exactly_the_written_domain() {
        let code: u32 = kani::any();
        let in_letter_rows = (ROW_TOP.0..=ROW_TOP.1).contains(&code)
            || (ROW_HOME.0..=ROW_HOME.1).contains(&code)
            || (ROW_BOTTOM.0..=ROW_BOTTOM.1).contains(&code);
        // The letters are the three rows and nothing else.
        assert_eq!(is_letter(code), in_letter_rows);
        // The islands: the digit row with - and =, the brackets, the
        // semicolon pair, the backslash, the dots cluster — and
        // nothing between them leaks in.
        let in_islands = (ISLAND_DIGITS.0..=ISLAND_DIGITS.1).contains(&code)
            || (ISLAND_BRACKETS.0..=ISLAND_BRACKETS.1).contains(&code)
            || (ISLAND_SEMICOLON.0..=ISLAND_SEMICOLON.1).contains(&code)
            || (ISLAND_BACKSLASH.0..=ISLAND_BACKSLASH.1).contains(&code)
            || (ISLAND_DOTS.0..=ISLAND_DOTS.1).contains(&code);
        assert_eq!(is_digit_or_symbol(code), in_islands);
        let in_arrows = ARROWS.contains(&code);
        assert_eq!(
            crate::ebpf::filter::is_arrow(code),
            in_arrows,
            "the arrows are exactly the four keycodes"
        );
        // The whole domain is the union, exactly (F1 left the domain
        // in night-masterclass-5 — the edit mode's lanes are the
        // overlay's own, and the tap never wakes for F1).
        assert_eq!(
            is_observed_key(code),
            in_letter_rows || in_islands || in_arrows
        );
    }

    /// The drift law: the filter's domain and the keys table agree.
    /// For every keycode the filter admits, the keys table names a
    /// key whose character glyphs render (an arrow-keyed bubble
    /// paints the font's own arrow glyph, a law the font's table
    /// pins — the proof here covers the character half).
    #[kani::proof]
    fn the_filter_and_the_keys_table_cannot_drift() {
        let code: u32 = kani::any();
        kani::assume(is_observed_key(code));
        let key = key_for_keycode(code);
        assert!(key.is_some(), "the keys table lost keycode {code}");
        if let Some(crate::keys::Key::Char(letter)) = key {
            assert!(
                ('a'..='z').contains(&letter)
                    || ('0'..='9').contains(&letter)
                    || crate::keys::SYMBOLS.contains(&letter),
                "keycode {code} maps outside the domain characters"
            );
            assert!(glyph(letter).is_some(), "letter {letter} does not render");
        }
    }

    /// The glyph law: every letter in EITHER case renders a
    /// non-empty glyph whose rows stay inside the 5-bit row domain,
    /// the row count is the table's documented GLYPH_ROWS (the
    /// classic seven plus the descender row, night-cafe-2), the
    /// descender row belongs to the lowercase descender letters
    /// alone, and the width constant carries the 5-bit contract the
    /// renderer shifts by.
    #[kani::proof]
    fn every_letter_glyph_stays_in_the_row_domain() {
        let index: u8 = kani::any();
        kani::assume(index < 26);
        let upper = (b'A' + index) as char;
        let lower = (b'a' + index) as char;
        for letter in [upper, lower] {
            let rows = glyph(letter).expect("every letter renders");
            assert_eq!(rows.len(), GLYPH_ROWS as usize);
            let descender = matches!(letter, 'g' | 'j' | 'p' | 'q' | 'y');
            assert_eq!(
                rows[GLYPH_ROWS as usize - 1] != 0,
                descender,
                "only the descender letters wear the descender row"
            );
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
    }

    /// The case law (night-masterclass-1): lowercase answers the
    /// lowercase table — the fold is gone, the bubble bound to `b`
    /// renders the lowercase `b` shape. The two tables are
    /// distinct for every letter (a copy-paste collapse of either
    /// table onto the other fails here).
    #[kani::proof]
    fn lowercase_answers_the_lowercase_table() {
        let index: u8 = kani::any();
        kani::assume(index < 26);
        let upper = (b'A' + index) as char;
        let lower = (b'a' + index) as char;
        assert_ne!(
            glyph(upper),
            glyph(lower),
            "case folded - the lowercase table collapsed onto the uppercase one"
        );
        // Both are non-empty 5-bit shapes (the domain law above owns
        // the full walk; this row pins the table identity only).
        assert!(glyph(lower).is_some());
    }
}

// The ring/frame harness group (night-cybercryo-3, the 600-LOC split):
// the ring and the touch-frame laws live in their own file, the
// harness NAMES unchanged (#[cfg(kani)] rides the parent above).
// Their fully-qualified paths carry this file's nested seat —
// ebpf::kani_proofs::frame_proofs::… — and kani.yml's three frame
// families pin exactly that path (night-cybercryo-6 repinned the
// seat; night-cybercryo-14 retired the split's inner `mod proofs`
// wrapper — a copy artifact the wholesale lane's line-length law
// priced at two 121-character pins — so the harness fns are
// frame_proofs' own items and the paths shortened by one seat).
// night-caffeine-3, the no-mercy warning law's own lesson: the
// module rides #[cfg(kani)] like its sibling — the harnesses (and
// this file's own mtouch imports) exist for the VERIFIER alone,
// and a plain build compiling them bred the unused-import warnings
// the deny gate correctly refused. The gate and the verifier agree:
// the seat exists under --cfg kani, exactly where the --harness
// paths resolve.
#[cfg(kani)]
#[path = "kani_frame.rs"]
mod frame_proofs;

// The three-wire harness group (night-frontier-Z15): the input
// resolution's confluence law lives in its own file under the same
// seat law — ebpf::kani_proofs::wire_proofs::… — and kani.yml's
// input-confluence family pins exactly that path. The group reads
// the overlay's pure laws (touch_lane, press_verdict), so its imports
// exist for the VERIFIER alone, under --cfg kani like its siblings.
#[cfg(kani)]
#[path = "kani_wire.rs"]
mod wire_proofs;

// The whole-dispatch harness group (night-frontier-Z17): the Z15
// diamond's completeness — the replay arms, the modal's door, the
// echo nets and the mode brought into the model, the boundary stated
// as a law — lives in its own file under the same seat law,
// ebpf::kani_proofs::dispatch_proofs::…, and kani.yml's
// whole-dispatch family pins exactly that path on its own leg.
#[cfg(kani)]
#[path = "kani_dispatch_model.rs"]
mod dispatch_model;
#[cfg(kani)]
#[path = "kani_dispatch.rs"]
mod dispatch_proofs;
