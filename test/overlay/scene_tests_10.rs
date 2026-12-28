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
