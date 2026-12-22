//! The status bar's context gauge: its figures match the context panel's, and its colour bands.

use super::*;

#[test]
fn the_gauge_counts_the_prompt_and_rounds_like_the_panel() {
    assert_eq!(prompt_tokens(1_000, 2_000, 500), 3_500);
    assert_eq!(percent_of(prompt_tokens(10_000, 180_000, 2_000), 400_000), 48);
    assert_eq!(percent_of(500_000, 400_000), 100);
}

#[test]
fn blue_below_79_orange_below_90_then_red() {
    assert_eq!(gauge_level(0), GaugeLevel::Normal);
    assert_eq!(gauge_level(78), GaugeLevel::Normal);
    assert_eq!(gauge_level(79), GaugeLevel::High);
    assert_eq!(gauge_level(89), GaugeLevel::High);
    assert_eq!(gauge_level(90), GaugeLevel::Full);
    assert_eq!(gauge_level(100), GaugeLevel::Full);
}
