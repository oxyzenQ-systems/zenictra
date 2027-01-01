// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests, part six of six: the judge and resize estate - the confirm judge's domain and strays, the edit constants, the oQs size hierarchy, the rule lines' gaps, and the panel_left fixture helper.

//! A pure move at the #[test] boundaries (night-cybercryo-8, the 600-LOC law): every test byte-identical, the wiring in scene.rs names the six parts.

use super::testkit::window_view;
use super::*;
use crate::keys::{Arrow, Key};
#[test]
fn the_confirm_judge_binds_the_domain_and_refuses_the_strays() {
    // night-cybercryo-2: the judge reads the SELECTED ROW (the
    // clicked key-x row wrote it) and the keyboard's buffer — the
    // same two-color verdicts, the same words, the same domain.
    let taken = [
        Key::Char('a'),
        Key::Char('b'),
        Key::Char('c'),
        Key::Char('d'),
    ];
    // The binds: a free letter on the default row, a free digit and
    // a free symbol on a SELECTED row, and every arrow word.
    for (no, key_buffer, expected) in [
        (1, "y", Key::Char('y')),
        (4, "5", Key::Char('5')),
        (2, "/", Key::Char('/')),
        (3, "left", Key::Arrow(Arrow::Left)),
        (1, "right", Key::Arrow(Arrow::Right)),
        (2, "up", Key::Arrow(Arrow::Up)),
        (1, "down", Key::Arrow(Arrow::Down)),
    ] {
        assert_eq!(
            kbd_confirm_judge(no, key_buffer, &taken),
            KbdConfirmVerdict::Bind { no, to: expected },
            "the typed {key_buffer:?} at row {no} binds"
        );
    }
    // The invalid keys (the yellow blip since night-cybercryo-21):
    // the typo, the mid-word, the out-of-domain word, the empty
    // buffer, the uppercase.
    for key_buffer in ["lefxf", "lef", "xy", "10", "", "LEFT", "zqx"] {
        match kbd_confirm_judge(1, key_buffer, &taken) {
            KbdConfirmVerdict::InvalidKey(word) => {
                assert!(
                    word.contains("not a domain key") || word.contains("empty"),
                    "the stray {key_buffer:?} names the domain or its own emptiness: {word}"
                );
            }
            other => panic!("the stray {key_buffer:?} must refuse, not {other:?}"),
        }
    }
    // The collisions — the taken key, in the owner's own spelling
    // (night-cybercryo-21: "debug: b is already use for key-2"): the
    // word names the key AND the row that owns it.
    match kbd_confirm_judge(2, "a", &taken) {
        KbdConfirmVerdict::Collision(word) => {
            assert_eq!(word, "a is already use for key-1", "the taken word")
        }
        other => panic!("a taken key must collide, not {other:?}"),
    }
    match kbd_confirm_judge(1, "d", &taken) {
        KbdConfirmVerdict::Collision(word) => {
            assert_eq!(word, "d is already use for key-4", "the row is the owner's")
        }
        other => panic!("a taken key must collide, not {other:?}"),
    }
    // The target's own key — the clean no-op, the same word naming
    // the selected row as the owner.
    match kbd_confirm_judge(2, "b", &taken) {
        KbdConfirmVerdict::SameKey(word) => {
            assert_eq!(word, "b is already use for key-2", "the same-key word")
        }
        other => panic!("the target's own key must no-op, not {other:?}"),
    }
    // The bad numbers — an out-of-range selected row and the empty
    // layout.
    for no in [9usize, 0, 44] {
        match kbd_confirm_judge(no, "y", &taken) {
            KbdConfirmVerdict::BadNumber(word) => {
                assert!(
                    word.contains("does not stand"),
                    "the stray row {no} names the layout: {word}"
                );
            }
            other => panic!("the stray row {no} must refuse, not {other:?}"),
        }
    }
    match kbd_confirm_judge(1, "y", &[]) {
        KbdConfirmVerdict::BadNumber(word) => {
            assert!(
                word.contains("no bubble stands"),
                "the empty layout: {word}"
            )
        }
        other => panic!("the empty layout must refuse, not {other:?}"),
    }
}

#[test]
fn the_edit_form_constants_carry_the_owners_clocks() {
    // night-cybergym-7: the 3-second settle retired with the old
    // lane (the confirm button owns the judging now — the owner's
    // own ask, "realtime, without the 3-second wait"); the clocks that
    // remain are the blip's cadence and the two buffers' caps.
    assert_eq!(EDIT_BLINK_MS, 400, "the blip's own pace");
    assert_eq!(
        EDIT_BUFFER_CAP, 8,
        "the cap holds the longest word twice over"
    );
}

#[test]
fn the_oqs_size_hierarchy_leads_with_the_titles() {
    // night-cybergym-8, the owner's ask ("make sure the sizes are
    // adjusted - do not make everything the same size, it could
    // become hard to read"): the window's rows ride TWO tiers, never one flat size — the brand
    // line and the section titles lead a tier above the body labels,
    // and the body rides the cells' own scale (one glyph law for a
    // row and its verb). The lead tier is 21 px of glyph (5x7 at
    // scale 3), the body 14 px (scale 2) — the hierarchy the eye
    // reads before it reads a word.
    let (_, _, _, labels) = window_surface_centered(&window_view(), 1920, 1200);
    let brand = labels
        .iter()
        .find(|l| l.word.starts_with("zenictra"))
        .expect("the brand line");
    let main = labels
        .iter()
        .find(|l| l.word == "MAIN")
        .expect("the MAIN section title");
    let advanced = labels
        .iter()
        .find(|l| l.word == "ADVANCED")
        .expect("the ADVANCED section title");
    let body = labels
        .iter()
        .find(|l| l.word.starts_with("session:"))
        .expect("a body row");
    assert!(
        brand.scale > body.scale,
        "the brand line leads the body ({} vs {})",
        brand.scale,
        body.scale
    );
    assert_eq!(brand.scale, main.scale, "the titles share the lead tier");
    assert_eq!(main.scale, advanced.scale, "every section title leads");
    assert_eq!(
        body.scale,
        ((SHEET_ROW_H - 8) / 7).max(1),
        "the body rides the cells' own scale"
    );
    assert_eq!(
        brand.scale,
        ((SHEET_ROW_H - 8) / 7).max(1) + 1,
        "one tier up"
    );
}

// ── night-cybergym-9, the rule lines: the sub-box gap craft ──

#[test]
fn the_rule_lines_carry_the_sub_box_gaps() {
    // The owner's ask: "the content has a gap/border sub-box ... use
    // a smooth line like the bottom-border indicator's style, and
    // below it, above the close button, because the last gap
    // boundary is there" — every group separator is a RULE row: an
    // empty word on the rule flag, one full row slot, the bar
    // spanning the content's width; the banner's rule leads below
    // the title. night-cybermaster-5, the owner's revision: a rule
    // separates GROUPS and nothing else — the rule between the save
    // row and the float door and the six that stood between every
    // two look rows are gone (too many bars cut the blackhole
    // backdrop). night-engrave-1, the owner's revision: the exit
    // verbs ride INSIDE the sub-box as the content's last group, so
    // the footer's gap line between the verbs and the version left
    // with them and the exit group opens with its own seam instead
    // (a rule separates GROUPS); the count of bars stands at eight
    // (the BARE DASH glyph night-cybergym-10 retired stays retired).
    // The slot law: a rule occupies one full row slot — the
    // estate's depth and every row's place are honest.
    let view = window_view();
    let (panel, _, _cells, labels) = window_surface_centered(&view, 1920, 1200);
    // night-cafe-6: the banner's rule is the viewport's CEILING bar —
    // a boundary bar (its rect IS the bar, the floor bar's mirror), not
    // a content separator; the content rules keep their row slots.
    let ceiling = window_rule_bars(panel)[0];
    let rules: Vec<&super::WindowLabel> = labels
        .iter()
        .filter(|l| l.rule && l.rect != ceiling)
        .collect();
    // The owner's eight seams (night-cybermaster-5), each named by
    // the labels it stands between; the header's ceiling bar is a
    // boundary and rides apart.
    assert_eq!(rules.len(), 8, "eight group seams and not one bar more");
    let seq: Vec<String> = labels
        .iter()
        .map(|l| {
            if l.rect == ceiling {
                "<ceiling>".to_string()
            } else if l.rule {
                "<rule>".to_string()
            } else {
                l.word.clone()
            }
        })
        .collect();
    // Each seam as (the label ABOVE the rule, the label BELOW it);
    // the exit group's own seam stands between the engine row and
    // the parting guide (night-engrave-1: the verbs ride the content
    // now, so the group opens like every group).
    let seams: [(&str, &str); 7] = [
        ("MAIN", "<rule>"),
        ("<rule>", "// click a key row, then confirm to save"),
        ("debug: none all fine", "session: zenictra"),
        ("debug: none all fine", "ADVANCED"),
        ("ADVANCED", "color: #a855f7"),
        ("opening-cinematic: oQs", "MASTER"),
        ("MASTER", "autodetect-canvas-screen: 1920x1200"),
    ];
    for (above, below) in seams {
        assert!(
            seq.windows(3)
                .any(|w| w[0] == above && w[1] == "<rule>" && w[2] == below),
            "a rule stands between {above:?} and {below:?}: {seq:?}"
        );
    }
    assert!(
        seq.windows(3)
            .any(|w| w[0] == "oQs-ZADC engine tune: adaptive"
                && w[1] == "<rule>"
                && w[2] == "// click turn-off-zenictra for a rest"),
        "the exit group's rule stands between the engine row and the parting guide: {seq:?}"
    );
    // The retired bars: none stands under any look row (the look
    // group is one group).
    for look in [
        "button-style: oQs",
        "button-size: 48",
        "button-fade: 1.0",
        "theme: oQs",
        "bubble-animation: aurora-lift",
    ] {
        let at = seq
            .iter()
            .position(|w| w == look)
            .expect("the look row rides");
        assert_ne!(
            seq[at + 1],
            "<rule>",
            "no rule stands under {look} (the look group is one group)"
        );
    }
    for label in &rules {
        assert!(
            label.word.is_empty(),
            "a rule rides an empty word, never a glyph"
        );
        let (lx, _ly, lw, lh) = label.rect;
        assert_eq!(lw, SHEET_CONTENT_FLOOR_W, "the bar spans the content");
        assert_eq!(lh, SHEET_ROW_H, "the rule occupies its full row slot");
        assert!(
            lx == panel_left(&view, 1920, 1200) + SHEET_PAD,
            "the bar starts at the content's own left edge"
        );
    }
    // The banner's rule (night-caffeine-2: the copyright row
    // retired, the rule rode up with it) — the estate's FIRST
    // boundary, directly under the title; since night-cafe-6 it is
    // the viewport's ceiling bar, the floor bar's exact mirror (the
    // owner's report: the header's line sat a row-slot's slack above
    // the stage while the footer's hugged it — no black band stands
    // between a boundary bar and the stage any more).
    assert!(labels[0].word.starts_with("zenictra"));
    assert!(labels[1].rule, "the banner rule leads the estate");
    assert_eq!(
        labels[1].rect, ceiling,
        "the banner rule IS the viewport's ceiling bar"
    );
    let (floor_x, floor_y, floor_w, floor_h) = window_rule_bars(panel)[1];
    assert_eq!(
        (ceiling.0, ceiling.2, ceiling.3),
        (floor_x, floor_w, floor_h),
        "the two boundary bars share x, width and height — the frame's own span, the floor bar's always"
    );
    let (viewport_top, viewport_bottom) = window_viewport(panel);
    assert_eq!(
        viewport_top - (ceiling.1 + ceiling.3),
        SHEET_RULE_MARGIN,
        "the ceiling bar rides the margin ABOVE the stage"
    );
    assert_eq!(
        floor_y - viewport_bottom,
        SHEET_RULE_MARGIN,
        "the floor bar rides the margin BELOW the stage — the mirror"
    );
    assert_eq!(
        floor_y - ceiling.1,
        viewport_bottom - viewport_top + 2 * SHEET_RULE_MARGIN + RULE_BAR_H,
        "the bars stand a viewport's height apart, margin to margin"
    );
    // The footer's BARE DASH: RETIRED (night-cybergym-10, the
    // owner's verdict, "a stale '-' sits under the
    // turn-off-zenictra button") — not one dash label stands anywhere in
    // the estate: every group boundary is a rule bar now, and the
    // pinned footer is the version rows alone, nothing else (the
    // verbs ride the content since night-engrave-1).
    let dashes: Vec<&super::WindowLabel> =
        labels.iter().filter(|l| !l.rule && l.word == "-").collect();
    assert!(
        dashes.is_empty(),
        "the footer's dash label retired — no bare `-` glyph remains"
    );
    // The footer's pinned labels (night-caffeine-2): the last two
    // rows carry the package's own version with the build's commit
    // hash, and the author's line — both cut at compile time.
    let last = labels.last().expect("the estate carries labels");
    assert!(
        last.word == "by rezky_nightky (oxyzenQ)",
        "the footer's last pinned label is the author's row (found {:?})",
        last.word
    );
    let version = labels
        .iter()
        .rev()
        .nth(1)
        .expect("the version row rides beside the author's");
    assert!(
        version.word.starts_with('v') && version.word.contains('('),
        "the version row carries the package's version and the commit"
    );
    // The exit group's own order (night-engrave-1, read at the
    // scroll's ceiling where the group stands in the viewport): the
    // group's seam (the estate's last content rule) above the
    // parting guide, the guide above the verbs, the last verb's row
    // landed on the viewport's floor, and the footer's version rows
    // below the floor bar — the footer carries no rule of its own
    // (the gap line left with the verbs). The scroll ceiling's pin
    // owns the depth law, over cells and labels together.
    let max = window_scroll_max(&view, 1920, 1200);
    let (panel_end, _, cells_end, labels_end) = window_surface_centered_at(&view, 1920, 1200, max);
    let (_top, floor) = window_viewport(panel_end);
    let ceiling_end = window_rule_bars(panel_end)[0];
    let exit_rule = labels_end
        .iter()
        .rev()
        .find(|l| l.rule && l.rect != ceiling_end)
        .expect("the exit group's seam rides")
        .rect;
    let guide = labels_end
        .iter()
        .find(|l| l.word == "// click turn-off-zenictra for a rest")
        .expect("the parting guide rides")
        .rect;
    let close = cells_end
        .iter()
        .find(|c| c.word == "close")
        .expect("the close verb rides the content's end")
        .rect;
    let last_verb = cells_end
        .iter()
        .find(|c| c.word == "turn-off-zenictra")
        .expect("the turn-off verb rides the content's end")
        .rect;
    let author = labels_end.last().expect("the author's row rides").rect;
    assert!(
        exit_rule.1 + exit_rule.3 <= guide.1
            && guide.1 + guide.3 <= close.1
            && close.1 + close.3 <= last_verb.1
            && last_verb.1 + last_verb.3 == floor
            && floor <= author.1,
        "the exit group reads seam, guide, close, turn-off on the floor, the footer below"
    );
    // No rule rides the footer: its two labels are the version and
    // the author's rows alone.
    for footer in &labels_end[labels_end.len() - SHEET_FOOTER_LABELS..] {
        assert!(!footer.rule, "no rule rides the footer ({:?})", footer.word);
    }
}

/// The panel's left edge at the canvas's center — the helper the
/// rule test reads (the same clamp the centered build carries).
fn panel_left(view: &super::WindowView, w: i32, h: i32) -> i32 {
    let (panel, _, _, _) = window_surface_centered(view, w, h);
    panel.0
}
