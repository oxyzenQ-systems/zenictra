// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The oklab law at the source (night-cafe-2, the owner's word:
//! every color walks oklab - "no other option"). The byte pins in
//! the ninth seat prove the pipeline's arithmetic; this seat proves
//! the law has NO EXCEPTION in the paint lane: no scene source holds
//! a channel-space blend (`Rgb::lerp`), which was the estate's
//! gradient walk before the night and would be a silent second
//! pipeline the moment one returned.

use std::path::Path;

/// Every `.rs` file the paint lane owns: the scene module and its
/// children. The walk is the tree's own - a new child file joins the
/// law the moment it lands.
fn scene_sources() -> Vec<(String, String)> {
    let mut files = Vec::new();
    let root = Path::new("src/overlay");
    let scene = std::fs::read_to_string(root.join("scene.rs")).expect("scene.rs is in the tree");
    files.push(("scene.rs".to_string(), scene));
    let mut children: Vec<_> = std::fs::read_dir(root.join("scene"))
        .expect("the scene directory")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    children.sort();
    for path in children {
        let name = path
            .file_name()
            .expect("a child has a name")
            .to_string_lossy()
            .into_owned();
        let text = std::fs::read_to_string(&path).expect("a scene child reads");
        files.push((name, text));
    }
    files
}

#[test]
fn the_paint_lane_holds_no_channel_space_blend() {
    let files = scene_sources();
    assert!(
        files.len() > 10,
        "the walk found the lane ({} files)",
        files.len()
    );
    let offenders: Vec<&str> = files
        .iter()
        .filter(|(_, text)| text.contains(".lerp("))
        .map(|(name, _)| name.as_str())
        .collect();
    assert!(
        offenders.is_empty(),
        "a channel-space blend returned to the paint lane: {offenders:?} - every color walks oklab"
    );
}

#[test]
fn the_paint_lane_names_the_pipeline() {
    // The law is one module, and the painters that mix name it: the
    // bubble fill, the console, the boxes, the cell fill and the
    // letter's dim ink all read `oklab::`.
    let files = scene_sources();
    let named: Vec<&str> = files
        .iter()
        .filter(|(_, text)| text.contains("oklab::"))
        .map(|(name, _)| name.as_str())
        .collect();
    for painter in [
        "scene.rs",
        "bubble_paint.rs",
        "paint_box.rs",
        "painters.rs",
        "render.rs",
    ] {
        assert!(
            named.contains(&painter),
            "{painter} does not read the oklab pipeline (readers: {named:?})"
        );
    }
    // And the pipeline module itself is the only place the two
    // transforms live.
    let oklab = &files
        .iter()
        .find(|(name, _)| name == "oklab.rs")
        .expect("the pipeline module")
        .1;
    let holders: Vec<&str> = files
        .iter()
        .filter(|(name, text)| name != "oklab.rs" && text.contains("0.412_221_470_8"))
        .map(|(name, _)| name.as_str())
        .collect();
    assert!(
        holders.is_empty(),
        "a second oklab transform lives outside the pipeline: {holders:?}"
    );
    assert!(
        oklab.contains("0.412_221_470_8"),
        "the pipeline carries Ottosson's matrix"
    );
}

#[test]
fn a_solid_ramp_reads_the_color_at_every_weight() {
    // The fast path is exact: a solid pair never walks, so its ramp
    // is the color at the ends and the middle - and the ramp's cache
    // hands the same cells back for the pair (one build, many reads).
    let color = crate::config::Rgb {
        r: 0xa8,
        g: 0x55,
        b: 0xf7,
    };
    let solid = super::oklab::Ramp::solid(color);
    assert_eq!(solid.at(0.0), color, "the solid's start is the color");
    assert_eq!(solid.at(0.5), color, "the solid's middle is the color");
    assert_eq!(solid.at(1.0), color, "the solid's end is the color");
    // The walk's ends are the pair itself, byte-exact.
    let bottom = crate::config::Rgb {
        r: 0x28,
        g: 0x18,
        b: 0x38,
    };
    let ramp = super::oklab::Ramp::new(color, bottom);
    assert_eq!(ramp.at(0.0), color, "the walk starts at the top");
    assert_eq!(ramp.at(1.0), bottom, "the walk ends at the bottom");
    assert_eq!(ramp.at(-1.0), color, "below the walk clamps to the top");
    assert_eq!(ramp.at(7.0), bottom, "past the walk clamps to the bottom");
    // The ramp is the mix, sampled: the middle cell is the direct
    // mix at the same weight (the cost law never changed the paint).
    assert_eq!(
        ramp.at(128.0 / 255.0),
        super::oklab::mix(color, bottom, 128.0 / 255.0),
        "the ramp's cell is the mix at that weight"
    );
}

#[test]
fn the_ramp_cache_hands_the_same_cells_back_for_a_pair() {
    // The cache is the cost law's whole story: a pair seen again must
    // not rebuild. Two ramps for one pair share their cells (an Rc
    // pointer), and a different pair never shares.
    let a = crate::config::Rgb {
        r: 0x11,
        g: 0x22,
        b: 0x33,
    };
    let b = crate::config::Rgb {
        r: 0xdd,
        g: 0xcc,
        b: 0xbb,
    };
    let c = crate::config::Rgb {
        r: 0x01,
        g: 0x02,
        b: 0x03,
    };
    let first = super::oklab::Ramp::new(a, b);
    let again = super::oklab::Ramp::new(a, b);
    let other = super::oklab::Ramp::new(a, c);
    assert!(
        super::oklab::Ramp::share_cells(&first, &again),
        "a pair seen twice reads one build"
    );
    assert!(
        !super::oklab::Ramp::share_cells(&first, &other),
        "a different pair is a different walk"
    );
    assert_eq!(first.at(0.3), again.at(0.3), "and the reads agree");
}

#[test]
#[ignore = "the local visual preview lane — the face at small sizes to /tmp for the eye"]
fn oqs_font_small_size_preview() {
    // The confusables the owner named (9 against g) and their
    // neighbours, at the small bubble sizes, next to the window's
    // own label scale.
    let keys = [
        '9', 'g', 'q', 'a', 'o', '0', 'O', '1', 'l', 'I', '5', 'S', '2', 'Z', '8', 'B',
    ];
    let sizes = [28_i32, 32, 36, 44];
    let cell = 64;
    let (w, h) = (cell * keys.len() as i32, cell * sizes.len() as i32 + 120);
    let mut sheet = vec![0xFF_10_10_18u32; (w * h) as usize];
    for (row, size) in sizes.iter().enumerate() {
        let mut s = super::testkit::style();
        s.size = *size;
        eprintln!(
            "PREVIEW size={size} glyph_scale={} shape={:?}",
            super::bubble_paint::glyph_scale_for(s.shape, *size),
            s.shape
        );
        for (col, key) in keys.into_iter().enumerate() {
            let bubble = crate::config::Bubble {
                key: crate::keys::Key::Char(key),
                x: col as i32 * cell + (cell - size) / 2,
                y: row as i32 * cell + (cell - size) / 2,
                inject: crate::config::default_inject_for(crate::keys::Key::Char(key)),
            };
            let mut chrome =
                super::testkit::chrome_window(super::testkit::window_view(), (-10_000, -10_000));
            chrome.window = None;
            chrome.brand = None;
            chrome.brand_laser = false;
            super::render_scene(&mut sheet, w, h, &[bubble], &[], None, None, &chrome, &s);
        }
    }
    // The window's own label scale: the word box at scale 3 on a
    // dark plate, the words the owner reads.
    let words = [
        "key-9",
        "key-g",
        "grip jqy p",
        "close",
        "#a855f7",
        "O0o 1lI 5S 2Z",
    ];
    let (px, mut py) = (8_i32, cell * sizes.len() as i32 + 8);
    for word in words {
        let gw = (word.chars().count() as i32 * 6 - 1).max(0) * 3;
        let plate = super::testkit::style();
        super::paint_box::paint_word_box(
            &mut sheet,
            w,
            h,
            (px, py, gw + 16, 26),
            word,
            3,
            1.0,
            &plate,
            5.0,
        );
        py += 22;
    }
    let mut out = Vec::with_capacity((w * h * 3) as usize);
    for p in &sheet {
        out.push(((p >> 16) & 0xFF) as u8);
        out.push(((p >> 8) & 0xFF) as u8);
        out.push((p & 0xFF) as u8);
    }
    let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
    ppm.extend_from_slice(&out);
    std::fs::write("/tmp/oqs_font_preview.ppm", ppm).expect("the sheet writes");
}

#[test]
fn the_descender_letters_ride_whole_on_every_shape_and_size() {
    // The descender law's no-clip half (night-cafe-2): g, j, p, q and
    // y carry ink below the baseline, and on every shape at every
    // size in the band the ink that paints is exactly the ink the
    // seat predicts - the tail steps the scale down where the
    // silhouette would cut it, never losing a stroke.
    for size in [12_i32, 20, 28, 36, 48, 96] {
        for shape in crate::settings::AdcStyle::ALL {
            for c in ['g', 'j', 'p', 'q', 'y'] {
                let (w, h) = (128, 128);
                let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
                let (bx, by) = ((w - size) / 2, (h - size) / 2);
                let bubbles = [crate::config::Bubble {
                    key: crate::keys::Key::Char(c),
                    x: bx,
                    y: by,
                    inject: crate::config::default_inject_for(crate::keys::Key::Char(c)),
                }];
                let mut s = super::testkit::style();
                s.shape = shape;
                s.opacity = 1.0;
                s.size = size;
                let mut chrome = super::testkit::chrome_window(
                    super::testkit::window_view(),
                    (-10_000, -10_000),
                );
                chrome.window = None;
                super::render_scene(&mut pixels, w, h, &bubbles, &[], None, None, &chrome, &s);
                let full = super::premultiplied(super::LETTER_INK, 1.0);
                let ink = (by..by + size)
                    .flat_map(|py| (bx..bx + size).map(move |px| (py, px)))
                    .filter(|&(py, px)| pixels[(py * w + px) as usize] == full)
                    .count();
                let expected = super::testkit::krypton_full_ink(c, shape, size);
                assert_eq!(
                    i64::try_from(ink).expect("usize into i64"),
                    expected,
                    "the descender letter {c} rides {shape:?} whole at {size} px: {ink} painted, \
                     {expected} predicted"
                );
            }
        }
    }
}

#[test]
fn the_descender_letter_seats_on_its_ink_and_steps_down_only_to_fit() {
    // The seat's arithmetic: at the default size on the circle a
    // descender letter keeps the cell's scale (5) and its ink - the
    // rows from the first inked one to the descender row - is
    // centered in the bubble; the 9 keeps the geometric seat (its
    // ink fills the classic cell, no lift, no descender).
    let glyph = |c: char| crate::overlay::font::oqs_glyph(c).expect("the glyph");
    let circle = crate::settings::AdcStyle::Circle;
    let (g_scale, g_top) = super::bubble_paint::seat_glyph(circle, 48, Some(glyph('g')), true);
    assert_eq!(
        g_scale, 5,
        "the g keeps the cell's scale at the default size"
    );
    let ink_rows = 6; // rows 2..=7
    assert_eq!(
        g_top,
        (48 - ink_rows * 5) / 2 - 2 * 5,
        "the g's ink (its bowl and tail) is centered in the bubble"
    );
    let (nine_scale, nine_top) =
        super::bubble_paint::seat_glyph(circle, 48, Some(glyph('9')), false);
    assert_eq!(nine_scale, 5);
    assert_eq!(nine_top, (48 - 35) / 2, "the 9 keeps the geometric seat");
    // The step-down, measured (night-cafe-2): the g's ink is six
    // rows - shorter than the seven-row cell - so seated on its ink
    // it fits wherever the cell fits and never steps on the circle;
    // the p's and the y's ink is seven rows hung one row low, and on
    // the circle at 44 px the cell's scale (5) would push the tail's
    // corner past the silhouette, so the seat steps to 4 - never
    // under 1, never above the cell's own scale.
    for c in ['g', 'q', 'j'] {
        for size in [12_i32, 20, 28, 36, 44, 48, 64, 96] {
            let (scale, _) = super::bubble_paint::seat_glyph(circle, size, Some(glyph(c)), true);
            assert_eq!(
                scale,
                super::bubble_paint::glyph_scale_for(circle, size),
                "{c} at {size}"
            );
        }
    }
    let (p_scale, _) = super::bubble_paint::seat_glyph(circle, 44, Some(glyph('p')), true);
    assert_eq!(
        p_scale, 4,
        "the p's tail steps the circle's 44 px seat down from 5"
    );
    assert_eq!(super::bubble_paint::glyph_scale_for(circle, 44), 5);
    for shape in crate::settings::AdcStyle::ALL {
        for c in ['g', 'j', 'p', 'q', 'y'] {
            for size in [12_i32, 16, 20, 24, 36, 44, 60, 96] {
                let (scale, top) =
                    super::bubble_paint::seat_glyph(shape, size, Some(glyph(c)), true);
                let cell = super::bubble_paint::glyph_scale_for(shape, size);
                assert!(
                    scale >= 1 && scale <= cell,
                    "{c} on {shape:?} at {size}: scale {scale}"
                );
                let first = (0..8).find(|r| glyph(c)[*r] != 0).expect("inked") as i32;
                assert!(
                    top + first * scale >= 0,
                    "the first inked row starts inside the bubble: {c} on {shape:?} at {size}"
                );
            }
        }
    }
}
