// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

// Tests for the bubble renderer (src/overlay/bubble.rs). The Wayland
// lanes themselves need a live compositor — the owner's desktop, the
// spike binary's job; these pin the pure pixel geometry.

use super::*;

#[test]
fn the_bubble_fills_its_circle_and_clears_its_corners() {
    // The renderer's contract is the BUBBLE_SIZE buffer (the fixed
    // glyph scale is tuned for it).
    let size = BUBBLE_SIZE;
    let mut pixels = vec![0xDEAD_BEEF_u32; (size * size) as usize];
    render_bubble(&mut pixels, size, size, 'A');
    // A body point left of the glyph box (x=14, y=40: inside the
    // circle, outside the letter) is bubble fill; the center pixel
    // itself is the letter's crossbar — the corner is transparent.
    let body = pixels[(40 * size + 14) as usize];
    assert_eq!(
        body, BUBBLE_FILL,
        "a body pixel outside the letter is the bubble fill"
    );
    let center = pixels[(size * size / 2 + size / 2) as usize];
    assert_eq!(
        center, LETTER_INK,
        "the letter's crossbar covers the center"
    );
    let corner = pixels[0];
    assert_eq!(
        corner, 0,
        "the corner pixel is transparent (the round shape)"
    );
}

#[test]
fn the_letter_paints_its_ink_inside_the_glyph_box() {
    let size = BUBBLE_SIZE;
    let mut pixels = vec![0_u32; (size * size) as usize];
    render_bubble(&mut pixels, size, size, 'A');
    let ink = pixels.iter().filter(|&&p| p == LETTER_INK).count();
    // The glyph 'A' carries 18 lit font pixels (3+2+2+5+2+2+2); at
    // scale 8 each becomes 8x8 ink pixels, and every glyph-box corner
    // sits inside the fill zone (max glyph-corner distance from the
    // center is about 34.4 px, the ring starts at 38).
    assert_eq!(
        ink,
        (18 * GLYPH_SCALE * GLYPH_SCALE) as usize,
        "the letter ink pixel count drifted from the glyph's shape"
    );
}

#[test]
fn the_ring_border_exists_between_fill_and_edge() {
    let size = BUBBLE_SIZE;
    let mut pixels = vec![0_u32; (size * size) as usize];
    render_bubble(&mut pixels, size, size, 'A');
    assert!(
        pixels.contains(&BUBBLE_RING),
        "the ring border color is nowhere in the frame"
    );
}

#[test]
fn an_unmappable_letter_still_draws_the_bubble_body() {
    let size = BUBBLE_SIZE;
    let mut pixels = vec![0xAAAA_AAAA_u32; (size * size) as usize];
    // '@' has no glyph: the bubble body still renders, the letter is
    // simply absent — the renderer never panics on input.
    render_bubble(&mut pixels, size, size, '@');
    assert_eq!(pixels[(size * size / 2 + size / 2) as usize], BUBBLE_FILL);
    assert!(!pixels.contains(&LETTER_INK));
}
