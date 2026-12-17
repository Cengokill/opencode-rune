//! Seasonal activity indicators: on a few dates of the year, a small animated illustration
//! stands in for the Soft Radar ring of a working conversation. A deliberate addition of this
//! fork: the official app (`packages/ui` `ActivityRing`) always draws the ring.
//!
//! The shell resolves the local date into a [`Look`] and publishes it with [`set_look`]; an app
//! that never does keeps the standard ring. Generic loading (`style::busy_glyph`) is untouched.

use std::sync::atomic::{AtomicU8, Ordering};

pub mod calendar;
mod events;
pub mod indicator;

pub use calendar::{Event, event_on};
pub use indicator::{Motion, glyph};

/// The reader's choice (Settings › Appearance).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Mode {
    /// The illustrations in their colours on their dates.
    #[default]
    Auto,
    /// The same calendar, in the ring's own ink.
    Mono,
    /// The ring all year.
    Off,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Auto, Mode::Mono, Mode::Off];

    pub const fn name(self) -> &'static str {
        match self {
            Mode::Auto => "auto",
            Mode::Mono => "mono",
            Mode::Off => "off",
        }
    }

    pub fn parse(name: &str) -> Mode {
        Mode::ALL.into_iter().find(|m| m.name() == name).unwrap_or_default()
    }
}

/// What a working conversation's indicator looks like today.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Look {
    #[default]
    Standard,
    Seasonal { event: Event, mono: bool },
}

impl Look {
    /// The look `mode` gives on a civil date.
    pub fn on(mode: Mode, year: i32, month: u32, day: u32) -> Look {
        match (mode, event_on(year, month, day)) {
            (Mode::Off, _) | (_, None) => Look::Standard,
            (mode, Some(event)) => Look::Seasonal { event, mono: mode == Mode::Mono },
        }
    }

    const fn code(self) -> u8 {
        match self {
            Look::Standard => 0,
            Look::Seasonal { event, mono } => 1 + (event as u8) * 2 + mono as u8,
        }
    }

    fn from_code(code: u8) -> Look {
        match code.checked_sub(1) {
            None => Look::Standard,
            Some(n) => Look::Seasonal { event: Event::ALL[usize::from(n / 2) % Event::ALL.len()], mono: n % 2 == 1 },
        }
    }
}

static LOOK: AtomicU8 = AtomicU8::new(0);

/// The look every window's activity indicators draw.
pub fn look() -> Look {
    Look::from_code(LOOK.load(Ordering::Relaxed))
}

/// Publishes today's look. A change moves [`crate::themes::generation`], so every row memoized
/// on the palette builds again with the new glyph.
pub fn set_look(look: Look) {
    if LOOK.swap(look.code(), Ordering::Relaxed) != look.code() {
        crate::themes::invalidate();
    }
}
