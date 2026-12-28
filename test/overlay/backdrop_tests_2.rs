// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The backdrop lane's pins, part two: night-cafe-5's own candidate —
//! the long-horizon stars. The pure laws (the bow, the family, the
//! floor), the rendered stage (the lines and the sky on bytes), and
//! the pick. Split from part one at the file cap (the 600-LOC law).

// Part one's own law: the parent's glob, the only import shape both
// bins' mounts resolve identically (crate-absolute paths die in the
// spike; the parent's private use'd names die explicit).

use super::*;

#[test]
fn the_horizon_lines_bow_down_at_the_wings() {
    // night-cafe-5, the owner's own words: "line nya yang paling
    // ujung kanan dan kiri melengkung kebawah" — the lines run FLAT
    // at the stage's center and bow DOWNWARD by exactly
    // [`HORIZON_SAG`] at the far left and right, the planet's
    // horizon seen from the side. Pure.
    // Flat at the center: the parabola's derivative is zero there.
    let center = horizon_line_y(3, 0.0);
    assert_eq!(
        center,
        3.5 * HORIZON_LINE_GAP,
        "the line runs flat at the center: its y is the row's own"
    );
    // The bow: exactly SAG lower at both wings, symmetric.
    let left = horizon_line_y(3, -1.0);
    let right = horizon_line_y(3, 1.0);
    assert_eq!(left, center + HORIZON_SAG, "the far-left wing bows down");
    assert_eq!(right, center + HORIZON_SAG, "the far-right wing bows down");
    assert_eq!(left, right, "the bow is symmetric");
    // Monotone: the bow deepens with the distance from center.
    let quarter = horizon_line_y(3, 0.5);
    assert!(
        quarter > center && quarter < right,
        "the bow deepens monotonically: center {center} < quarter {quarter} < wing {right}"
    );
    // The family: the lines stand GAP apart at the center.
    let next = horizon_line_y(4, 0.0);
    assert_eq!(next - center, HORIZON_LINE_GAP, "the family's spacing");
}

#[test]
fn the_horizon_family_reads_as_lines_over_a_sky() {
    // night-cafe-5, the shape's own law: the weight peaks ON a
    // line's center (following the bow, column by column), falls to
    // the perceptual floor beyond the ridge's half-width, and never
    // drops under the floor — the sky stays lit, the lines read as
    // the horizon family above it. Pure.
    let sh = 281;
    // On the line's center at the stage's middle column: the peak.
    let peak_y = horizon_line_y(2, 0.0);
    let on_line = horizon_weight(peak_y, 0.0, sh);
    assert!(
        on_line > 0.99,
        "the weight peaks on the line's center: {on_line}"
    );
    // Beyond the ridge's half-width: exactly the floor.
    let past = horizon_weight(peak_y + HORIZON_LINE_HALF + 0.1, 0.0, sh);
    assert!(
        (past - HORIZON_FLOOR).abs() < 1e-9,
        "beyond the ridge the sky is the floor: {past}"
    );
    // Between two lines: the floor, never less.
    let between = horizon_weight(peak_y + HORIZON_LINE_GAP / 2.0, 0.0, sh);
    assert!(
        (between - HORIZON_FLOOR).abs() < 1e-9,
        "between lines the sky is the floor: {between}"
    );
    // The floor's PERCEPTUAL floor: the oklab LUT mixes the dark
    // ink's low weights to near-black bytes (the first cut's live
    // finding — a 0.12 floor was there and invisible), so the
    // constant rides high enough to read. A doc-law, stated beside
    // the pin that reads it; clippy refuses constant assertions.
    assert!(
        (HORIZON_FLOOR - 0.42).abs() < 1e-9,
        "the sky's floor is the tuned 0.42"
    );
    // The bow on the weight: at the far wing the SAME line's peak
    // sits SAG lower — the lit ridge follows the bow.
    let wing_peak_y = horizon_line_y(2, 1.0);
    let on_wing_line = horizon_weight(wing_peak_y, 1.0, sh);
    assert!(
        on_wing_line > 0.99,
        "the wing's ridge is found at the bowed y: {on_wing_line}"
    );
    let at_center_height = horizon_weight(peak_y, 1.0, sh);
    assert!(
        (at_center_height - HORIZON_FLOOR).abs() < 1e-9,
        "at the wing column the UNbowed y reads the sky, the ridge moved down: \\
         {at_center_height}"
    );
}

#[cfg(not(miri))]
#[test]
fn the_long_horizon_renders_its_lines_and_the_sky() {
    // night-cafe-5, rendered: the stage carries the family — a lit
    // ridge row near every line's bowed y, the lit sky between
    // (never void-black — night-caffeine-4's label law holds under
    // the new look), and the wing's ridge sitting LOWER than the
    // center's by the sag, the bow on bytes.
    let (w, h) = (1920, 1200);
    let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
    let s = testkit::style();
    let view = testkit::window_view();
    let (panel, _grip, _cells, _labels) = window_surface_centered(&view, w, h);
    let (viewport_top, _viewport_bottom) = window_viewport(panel);
    let mut chrome = testkit::chrome_window(view, chrome::console_home(w, s.size));
    chrome.window_origin = (panel.0, panel.1);
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    // The expected ridge rows come from the PURE law (the same fns
    // the stage build rides) — line 5, the sixth of the family, its
    // y at each column's normalized position. The bow is asserted
    // on BYTES at the PREDICTED rows, never by searching: the
    // dither means no pixel need land on the exact peak, and the
    // cells' brighter plates must never answer for the backdrop.
    let sx = panel.0 + SHEET_PAD;
    let sw = panel.2 - 2 * SHEET_PAD;
    let center_x = sx + sw / 2;
    let wing_x = sx + 4; // the stage's far-left wing
    let x_norm_of = |x: i32| -> f64 {
        ((f64::from(x - sx) + 0.5 - f64::from(sw) / 2.0) / (f64::from(sw) / 2.0)).clamp(-1.0, 1.0)
    };
    let ridge_y_at =
        |x: i32| -> i32 { viewport_top + horizon_line_y(5, x_norm_of(x)).floor() as i32 };
    let center_ridge = ridge_y_at(center_x);
    let wing_ridge = ridge_y_at(wing_x);
    assert!(
        wing_ridge - center_ridge >= 10,
        "the pure law predicts the bow on this stage: wing {wing_ridge} vs center \
         {center_ridge} (the sag rides the wing's normalized distance)"
    );
    // The rendered bytes agree: the ridge row reads the backdrop's
    // light (brighter than the sky twelve rows away) at BOTH
    // columns, and the sky is never void-black — the label law
    // (night-caffeine-4) holds under the new look.
    let brightness = |x: i32, y: i32| -> u32 {
        let v = pixels[(y * w + x) as usize];
        ((v >> 16 & 0xFF) + ((v >> 8) & 0xFF) + (v & 0xFF)) as u32
    };
    // The sky the ridge is compared against is the row TWELVE ABOVE
    // it — a label row's band on this estate, pure backdrop (the
    // row below a ridge can be a cell plate or the floor bar on
    // other estates, machinery that must never answer for the
    // backdrop's law).
    for &(x, y) in &[(center_x, center_ridge), (wing_x, wing_ridge)] {
        let ridge = brightness(x, y);
        let sky_above = brightness(x, (y - 12).max(viewport_top));
        assert!(
            ridge > sky_above,
            "the ridge at ({x},{y}) reads brighter than its sky above: \
             {ridge} vs {sky_above}"
        );
        assert!(
            sky_above > 0,
            "the sky above the ridge is lit, never void-black — \
             night-caffeine-4's label law holds under the horizon look"
        );
    }
}

#[test]
fn the_active_pick_is_a_named_candidate() {
    // night-cafe-5: the third candidate joined the named set, and
    // the owner's pick moved to it.
    assert!(
        WINDOW_BACKDROP == WindowBackdrop::AuroraVault
            || WINDOW_BACKDROP == WindowBackdrop::NebulaVignette
            || WINDOW_BACKDROP == WindowBackdrop::LongHorizonStars
    );
    assert_eq!(
        WINDOW_BACKDROP,
        WindowBackdrop::LongHorizonStars,
        "the owner's named pick: long-horizon stars"
    );
}
