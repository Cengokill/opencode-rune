//! Which event a civil date is, if any. Pure: the caller supplies the local date.

/// A date the indicator dresses up for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Event {
    /// 1 April.
    Fish,
    /// Gregorian Easter Sunday.
    Bell,
    /// 31 October.
    Pumpkin,
    /// 24 December.
    Gift,
}

impl Event {
    pub const ALL: [Event; 4] = [Event::Fish, Event::Bell, Event::Pumpkin, Event::Gift];
}

/// The event of `year-month-day`. Easter wins over April fools (1 April 2029 is the bell).
pub fn event_on(year: i32, month: u32, day: u32) -> Option<Event> {
    if (month, day) == easter(year) {
        return Some(Event::Bell);
    }
    match (month, day) {
        (4, 1) => Some(Event::Fish),
        (10, 31) => Some(Event::Pumpkin),
        (12, 24) => Some(Event::Gift),
        _ => None,
    }
}

/// `(month, day)` of Gregorian Easter Sunday (Meeus/Jones/Butcher).
fn easter(year: i32) -> (u32, u32) {
    let a = year.rem_euclid(19);
    let (b, c) = (year.div_euclid(100), year.rem_euclid(100));
    let (d, e) = (b.div_euclid(4), b.rem_euclid(4));
    let f = (b + 8).div_euclid(25);
    let g = (b - f + 1).div_euclid(3);
    let h = (19 * a + b - d - g + 15).rem_euclid(30);
    let (i, k) = (c / 4, c % 4);
    let l = (32 + 2 * e + 2 * i - h - k).rem_euclid(7);
    let m = (a + 11 * h + 22 * l) / 451;
    let n = h + l - 7 * m + 114;
    ((n / 31) as u32, (n % 31 + 1) as u32)
}

#[cfg(test)]
#[path = "calendar_tests.rs"]
mod tests;
