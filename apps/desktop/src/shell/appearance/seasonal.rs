//! The clock behind the seasonal activity indicators (`opencode_ui::seasonal`): which look
//! today's local date gives, rechecked at launch, when the preference changes and at every
//! wall-clock minute. A local midnight, a DST or time zone change all fall on a minute boundary,
//! and the first frame after a sleep finds the deadline long past.

use opencode_kernel::Slot;
use opencode_ui::seasonal::{Look, Mode, set_look};
use rune::{LocalTime, Tx};

use crate::App;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Clock {
    /// Nothing read yet.
    #[default]
    Unread,
    /// `look` holds for `mode` until the wall clock leaves the minute ending at `due_ms`.
    Read { mode: Mode, look: Look, due_ms: i64 },
    /// A story holds one look, whatever the date.
    Pinned(Look),
}

enum Event {
    Poll { mode: Mode, now_ms: i64 },
    /// A story holds one look.
    Pin(Look),
}

struct Effects {
    publish: Option<Look>,
    /// How long until the next check is due.
    wake_ms: Option<i64>,
}

fn step(clock: &mut Clock, event: Event) -> Effects {
    let (mode, now_ms) = match event {
        Event::Poll { mode, now_ms } => (mode, now_ms),
        Event::Pin(look) => {
            *clock = Clock::Pinned(look);
            return Effects { publish: Some(look), wake_ms: None };
        }
    };
    let still = |due_ms: i64| (now_ms < due_ms && now_ms >= due_ms - 60_000).then(|| due_ms - now_ms);
    match *clock {
        Clock::Pinned(look) => Effects { publish: Some(look), wake_ms: None },
        Clock::Read { mode: read, look, due_ms } if read == mode && still(due_ms).is_some() => {
            Effects { publish: Some(look), wake_ms: still(due_ms).filter(|_| mode != Mode::Off) }
        }
        Clock::Unread | Clock::Read { .. } => {
            let date = LocalTime::at(now_ms);
            let look = Look::on(mode, date.year, date.month, date.day);
            let due_ms = (now_ms.div_euclid(60_000) + 1) * 60_000;
            *clock = Clock::Read { mode, look, due_ms };
            Effects { publish: Some(look), wake_ms: (mode != Mode::Off).then_some(due_ms - now_ms) }
        }
    }
}

pub(crate) static CLOCK: Slot<Clock> = Slot::new();

/// Holds `look` in this window until the app closes (stories).
pub(crate) fn pin(s: &mut App, look: Look) {
    let mut clock = *s.kernel.slots.get(&CLOCK);
    let effects = step(&mut clock, Event::Pin(look));
    *s.kernel.slots.get_mut(&CLOCK) = clock;
    if let Some(look) = effects.publish {
        set_look(look);
    }
}

fn shown(clock: Clock) -> Look {
    match clock {
        Clock::Unread => Look::Standard,
        Clock::Read { look, .. } | Clock::Pinned(look) => look,
    }
}

/// Whether this window has to draw again.
pub(super) fn poll(s: &mut App, tx: &mut Tx) -> bool {
    let before = *s.kernel.slots.get(&CLOCK);
    let mut clock = before;
    let effects = step(&mut clock, Event::Poll { mode: s.settings.seasonal, now_ms: *s.now_ms });
    if clock != before {
        *s.kernel.slots.get_mut(&CLOCK) = clock;
    }
    if let Some(look) = effects.publish {
        set_look(look);
    }
    // A fixture's clock stands still: nothing to wait for.
    if let Some(ms) = effects.wake_ms.filter(|_| s.live()) {
        tx.wake_at(tx.clock() + ms as f64 / 1000.0);
    }
    shown(clock) != shown(before)
}
