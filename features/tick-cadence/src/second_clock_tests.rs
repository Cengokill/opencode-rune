//! The clock labels wake on their own while the window shows.

use super::*;

#[test]
fn waits_for_the_next_second_or_minute_only_while_visible() {
    assert_eq!(next_tick_delay(true, true, 61_250), Some(0.75));
    assert_eq!(next_tick_delay(true, false, 61_250), Some(58.75));
    assert_eq!(next_tick_delay(true, true, 2_000), Some(1.0));
    assert_eq!(next_tick_delay(false, true, 61_250), None);
}

#[test]
fn a_reader_wants_the_clock_until_it_stops_reading() {
    let mut clock = SecondClock::default();
    assert!(!clock.is_wanted());
    clock.read_second_ms(|| 10);
    assert!(clock.is_wanted());
    let tick = clock.plan_advance(11);
    assert!(tick.is_some());
    if let Some(tick) = tick {
        clock.apply(tick);
    }
    assert!(clock.is_wanted());
    let settle = clock.plan_advance(12);
    assert!(settle.is_some());
    if let Some(settle) = settle {
        clock.apply(settle);
    }
    assert!(!clock.is_wanted());
}
