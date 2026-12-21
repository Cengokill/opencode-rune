#![allow(clippy::unwrap_used, clippy::expect_used)]

use rune::Color;

use super::readable_on;

#[test]
fn black_ink_on_a_near_black_button_gives_way_to_white() {
    let button = Color { r: 42.0 / 255.0, g: 43.0 / 255.0, b: 47.0 / 255.0, a: 1.0 };
    assert_eq!(readable_on(button, Color::BLACK, Color::WHITE), Color::WHITE);
    // An ink that reads stays the theme's.
    assert_eq!(readable_on(button, Color::WHITE, Color::BLACK), Color::WHITE);
    assert_eq!(readable_on(Color::WHITE, Color::BLACK, Color::WHITE), Color::BLACK);
}
