//! The Achievements button of the sidebar after an achievement is earned in the normal display:
//! it lights up and swells for a moment (Cengokill's fork, no counterpart in the official app).
//! An explicit state machine: `step` moves it and returns what the caller must do.

use rune::Tx;

use crate::App;

/// Seconds the button stays lit if the page is not opened first.
const LIT_SECS: f64 = 8.0;

/// What the button shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Beacon {
    #[default]
    Idle,
    /// Lit until `until`; `round` counts the achievements that lit it, so each one plays the swell
    /// again.
    Lit { round: u32, until: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// An achievement was earned, at clock `now`.
    Earned { now: f64 },
    /// The clock moved to `now`.
    Tick { now: f64 },
    /// The page was opened.
    Opened,
}

/// What the caller does after a step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Effects {
    /// Wake the app at this clock time.
    pub wake_at: Option<f64>,
    /// The button changes: the sidebar redraws.
    pub redraw: bool,
}

pub fn step(state: &mut Beacon, event: Event) -> Effects {
    match (*state, event) {
        (Beacon::Idle, Event::Earned { now }) => lit(state, 1, now),
        (Beacon::Lit { round, .. }, Event::Earned { now }) => lit(state, round.wrapping_add(1), now),
        (Beacon::Lit { until, .. }, Event::Tick { now }) if now >= until => off(state),
        (Beacon::Lit { until, .. }, Event::Tick { .. }) => Effects { wake_at: Some(until), redraw: false },
        (Beacon::Lit { .. }, Event::Opened) => off(state),
        (Beacon::Idle, Event::Tick { .. } | Event::Opened) => Effects::default(),
    }
}

fn lit(state: &mut Beacon, round: u32, now: f64) -> Effects {
    let until = now + LIT_SECS;
    *state = Beacon::Lit { round, until };
    Effects { wake_at: Some(until), redraw: true }
}

fn off(state: &mut Beacon) -> Effects {
    *state = Beacon::Idle;
    Effects { wake_at: None, redraw: true }
}

/// The round of the swell the button plays now, when it is lit.
pub fn round(s: &App) -> Option<u32> {
    match s.kernel.slots.get(&super::BEACON) {
        Beacon::Lit { round, .. } => Some(*round),
        Beacon::Idle => None,
    }
}

/// Moves the beacon and runs what it asks for.
pub fn send(s: &mut App, event: Event, tx: &mut Tx) {
    let effects = step(s.kernel.slots.get_mut(&super::BEACON), event);
    if let Some(at) = effects.wake_at {
        tx.wake_at(at);
    }
}

/// Per frame: puts the button out when its time is up.
pub(super) fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
    if matches!(*s.kernel.slots.get(&super::BEACON), Beacon::Idle) {
        return false;
    }
    let effects = step(s.kernel.slots.get_mut(&super::BEACON), Event::Tick { now });
    if let Some(at) = effects.wake_at {
        tx.wake_at(at);
    }
    effects.redraw
}
