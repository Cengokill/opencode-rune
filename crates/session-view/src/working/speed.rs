//! The live speed beside Working: an estimate of the tokens per second the model streams, from the
//! text of its deltas (the provider counts tokens only when a step ends). It shows while text or
//! thoughts arrive and goes quiet once they stop, so a tool call shows no speed.

use std::collections::{HashMap, VecDeque};

use crate::TimelineHost;

/// How far back samples count, and how long without one before the speed is gone.
const WINDOW_MS: i64 = 2000;
const QUIET_MS: i64 = 1500;
/// Samples span at least this long before a rate is read, so one burst doesn't read as a spike.
const MIN_SPAN_MS: i64 = 400;
/// A token is about this many characters of English text.
const CHARS_PER_TOKEN: f32 = 4.0;

#[derive(Default)]
pub struct Speeds(HashMap<String, VecDeque<(i64, f32)>>);

/// What `Working` keeps of the speed: the text each session's model streams, and the active
/// session's rate in tokens per second as last drawn (none while it streams nothing).
#[derive(Default)]
pub struct Speed {
    pub speeds: Speeds,
    shown: Option<u32>,
}

impl Speed {
    /// Notes `delta`'s text arriving for `session` at `now`.
    pub fn feed(&mut self, session: &str, delta: &str, now: i64) {
        self.speeds.feed(session, delta, now);
    }
}

impl Speeds {
    /// Notes `delta`'s text arriving for `session` at `now` (wall clock, milliseconds).
    pub fn feed(&mut self, session: &str, delta: &str, now: i64) {
        let tokens = delta.chars().count() as f32 / CHARS_PER_TOKEN;
        let samples = self.0.entry(session.to_owned()).or_default();
        samples.push_back((now, tokens));
        while samples.front().is_some_and(|(at, _)| now - at > WINDOW_MS) {
            samples.pop_front();
        }
    }

    /// Forgets `session`'s samples once none is recent: nothing is left to read or to wake for.
    pub fn prune(&mut self, session: &str, now: i64) {
        if self.0.get(session).and_then(|s| s.back()).is_some_and(|(at, _)| now - at > WINDOW_MS) {
            self.0.remove(session);
        }
    }

    /// Forgets `session`'s samples: its run ended.
    pub fn clear(&mut self, session: &str) {
        self.0.remove(session);
    }

    /// Whether `session` has samples to age out, so a poll is worth waking for.
    pub fn live(&self, session: &str) -> bool {
        self.0.contains_key(session)
    }

    /// The tokens per second `session` streams at `now`, rounded; none when nothing arrived for a
    /// moment or too little has to say.
    pub fn rate(&self, session: &str, now: i64) -> Option<u32> {
        let samples = self.0.get(session)?;
        let (last, _) = *samples.back()?;
        if now - last > QUIET_MS {
            return None;
        }
        let kept: Vec<_> = samples.iter().filter(|(at, _)| now - at <= WINDOW_MS).collect();
        let (first, _) = **kept.first()?;
        let span = last - first;
        if span < MIN_SPAN_MS {
            return None;
        }
        // The first sample only marks where the span starts.
        let tokens: f32 = kept.iter().skip(1).map(|(_, t)| t).sum();
        Some((tokens * 1000.0 / span as f32).round() as u32)
    }
}

/// Reads the active session's speed again, at most every 250 ms while it has samples to age out.
/// True when what's drawn changed. A poll with nothing streamed and nothing drawn writes nothing,
/// so `Tracked<Working>` stays clean.
pub(super) fn tick<S: TimelineHost>(s: &mut S, tx: &mut rune::Tx) -> bool {
    let active = s.active_session_id().filter(|id| s.is_session_live(id)).map(str::to_owned);
    let w = s.working_state();
    if w.speed.shown.is_none() && !active.as_deref().is_some_and(|id| w.speed.speeds.live(id)) {
        return false;
    }
    let now = s.now_ms();
    let speed = &mut s.working_state_mut().speed;
    let rate = active.as_deref().and_then(|id| {
        speed.speeds.prune(id, now);
        speed.speeds.rate(id, now)
    });
    let waking = active.as_deref().is_some_and(|id| speed.speeds.live(id));
    let changed = speed.shown != rate;
    speed.shown = rate;
    if waking {
        tx.wake_after(std::time::Duration::from_millis(250));
    }
    changed
}

/// The active session's streaming speed, when it shows.
pub fn shown<S: TimelineHost>(s: &S, session: &str) -> Option<u32> {
    s.working_state().speed.shown.filter(|_| s.active_session_id() == Some(session))
}
