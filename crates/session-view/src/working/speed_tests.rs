//! The tokens per second shown beside Working.

use super::*;

/// 40 characters are about 10 tokens.
const TEN_TOKENS: usize = 40;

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
    s.feed("a", TEN_TOKENS * 100, 0);
    s.feed("a", TEN_TOKENS, 3_000);
    s.feed("a", TEN_TOKENS, 3_500);
    // The burst at 0 is past the 2 s window and no longer inflates the rate.
    assert_eq!(s.rate("a", 3_500), Some(20));
}

/// Feeds ten tokens every 100 ms from `from` through `to`.
fn stream(speed: &mut Speed, session: &str, from: i64, to: i64) {
    for at in (from..=to).step_by(100) {
        speed.feed(session, TEN_TOKENS, at);
    }
}

#[test]
fn the_figure_appears_then_moves_at_a_readable_pace() {
    let mut speed = Speed::default();
    stream(&mut speed, "a", 1_000, 1_500);
    assert!(speed.poll(Some("a"), 1_500));
    assert_eq!(speed.shown_rate("a"), Some(100));
    // Faster text, but the figure holds for a quarter of a second.
    speed.feed("a", TEN_TOKENS * 10, 1_600);
    assert!(!speed.poll(Some("a"), 1_600));
    assert_eq!(speed.shown_rate("a"), Some(100));
    assert!(speed.poll(Some("a"), 1_750));
    assert!(speed.shown_rate("a").is_some_and(|rate| rate > 100));
}

#[test]
fn a_stream_that_stops_takes_its_figure_away() {
    // A long tool call streams nothing: the last figure must not stay on screen.
    let mut speed = Speed::default();
    stream(&mut speed, "a", 1_000, 1_500);
    speed.poll(Some("a"), 1_500);
    assert!(!speed.poll(Some("a"), 1_500 + QUIET_MS));
    assert!(speed.waiting(Some("a")));
    assert!(speed.poll(Some("a"), 1_500 + QUIET_MS + 1));
    assert_eq!(speed.shown_rate("a"), None);
    // The samples age out, then there is nothing left to poll or wake for.
    speed.poll(Some("a"), 1_500 + WINDOW_MS + 1);
    assert!(!speed.waiting(Some("a")));
}

#[test]
fn a_run_that_ends_or_another_session_clears_at_once() {
    let mut speed = Speed::default();
    stream(&mut speed, "a", 1_000, 1_500);
    speed.poll(Some("a"), 1_500);
    assert_eq!(speed.shown_rate("b"), None);
    assert!(speed.poll(Some("b"), 1_510));
    assert_eq!(speed.shown_rate("a"), None);
    speed.poll(Some("a"), 1_520);
    assert!(speed.poll(None, 1_530));
    assert_eq!(speed.shown_rate("a"), None);
}

#[test]
fn a_poll_with_nothing_new_changes_nothing() {
    let mut speed = Speed::default();
    assert!(!speed.waiting(Some("a")));
    assert!(!speed.due(Some("a"), 1_000));
    stream(&mut speed, "a", 1_000, 1_500);
    speed.poll(Some("a"), 1_500);
    assert!(!speed.due(Some("a"), 1_500));
}

#[test]
fn the_tail_row_is_rebuilt_when_the_figure_moves() {
    // The running turn's tail row is memoized on this: without the figure it stayed frozen.
    let mut working = crate::working::Working::default();
    let before = working.tail_version("a");
    stream(&mut working.speed, "a", 1_000, 1_500);
    working.speed.poll(Some("a"), 1_500);
    assert_ne!(working.tail_version("a"), before);
    assert_eq!(working.tail_version("b"), before);
}
