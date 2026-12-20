//! The tokens per second shown beside Working.

use super::*;

/// 40 characters are about 10 tokens.
const TEN_TOKENS: &str = "0123456789012345678901234567890123456789";

#[test]
fn a_steady_stream_reads_its_rate() {
    let mut s = Speeds::default();
    for i in 0..=10 {
        s.feed("a", TEN_TOKENS, 1_000 + i * 100);
    }
    // 10 deltas of 10 tokens after the first, over 1 s.
    assert_eq!(s.rate("a", 2_000), Some(100));
}

#[test]
fn too_short_a_burst_says_nothing() {
    let mut s = Speeds::default();
    s.feed("a", TEN_TOKENS, 1_000);
    s.feed("a", TEN_TOKENS, 1_100);
    assert_eq!(s.rate("a", 1_100), None);
}

#[test]
fn the_rate_goes_quiet_then_the_samples_go() {
    let mut s = Speeds::default();
    s.feed("a", TEN_TOKENS, 1_000);
    s.feed("a", TEN_TOKENS, 1_500);
    assert_eq!(s.rate("a", 1_500), Some(20));
    assert_eq!(s.rate("a", 1_500 + QUIET_MS + 1), None);
    assert!(s.live("a"));
    s.prune("a", 1_500 + WINDOW_MS + 1);
    assert!(!s.live("a"));
}

#[test]
fn sessions_are_kept_apart() {
    let mut s = Speeds::default();
    s.feed("a", TEN_TOKENS, 1_000);
    s.feed("a", TEN_TOKENS, 1_500);
    assert_eq!(s.rate("b", 1_500), None);
    assert!(!s.live("b"));
}

#[test]
fn old_samples_leave_the_window() {
    let mut s = Speeds::default();
    s.feed("a", &TEN_TOKENS.repeat(100), 0);
    s.feed("a", TEN_TOKENS, 3_000);
    s.feed("a", TEN_TOKENS, 3_500);
    // The burst at 0 is past the 2 s window and no longer inflates the rate.
    assert_eq!(s.rate("a", 3_500), Some(20));
}
