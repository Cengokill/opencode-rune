//! In dark mode a see-through project image gets a white plate.

use super::*;
use crate::pixels::RgbaImage;

fn palette(dark: bool, forced: bool) -> Palette {
    let c = Color::BLACK;
    Palette { dark, forced, avatars: [(c, c); 9], fg: c, ink: c, bg: c, tile: c, ring: c }
}

fn image(alpha: u8) -> RgbaImage {
    let mut bytes = vec![255u8; 4 * 4 * 4];
    bytes[3] = alpha;
    RgbaImage::from_raw(4, 4, bytes).unwrap_or_else(|| unreachable!("4x4 RGBA is 64 bytes"))
}

#[test]
fn only_dark_mode_and_see_through_images_get_the_plate() {
    assert!(needs_white_plate(&palette(true, false), &image(0)));
    assert!(!needs_white_plate(&palette(true, false), &image(255)));
    assert!(!needs_white_plate(&palette(false, false), &image(0)));
    assert!(!needs_white_plate(&palette(true, true), &image(0)));
}
