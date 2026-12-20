//! The dates the indicator dresses up for.

use super::*;

#[test]
fn easter_sundays_are_right() {
    // Gregorian Easter, from published tables.
    for (year, month, day) in [(2024, 3, 31), (2025, 4, 20), (2026, 4, 5), (2027, 3, 28), (2038, 4, 25), (2285, 3, 22)] {
        assert_eq!(easter(year), (month, day), "Easter {year}");
        assert_eq!(event_on(year, month, day), Some(Event::Bell));
    }
}

#[test]
fn fixed_dates() {
    assert_eq!(event_on(2026, 4, 1), Some(Event::Fish));
    assert_eq!(event_on(2026, 10, 31), Some(Event::Pumpkin));
    assert_eq!(event_on(2026, 12, 24), Some(Event::Gift));
    assert_eq!(event_on(2026, 12, 25), None);
    assert_eq!(event_on(2026, 7, 14), None);
}

/// 1 April 2029 is Easter Sunday: the bell wins over the fish.
#[test]
fn easter_wins_over_april_fools() {
    assert_eq!(easter(2029), (4, 1));
    assert_eq!(event_on(2029, 4, 1), Some(Event::Bell));
}
