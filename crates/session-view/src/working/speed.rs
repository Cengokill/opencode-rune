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
/// A drawn figure holds this long before another replaces it, so it stays readable; samples are
/// read again at the same pace.
const REFRESH_MS: i64 = 250;
/// A token is about this many characters of English text.
const CHARS_PER_TOKEN: f32 = 4.0;

#[derive(Default)]
pub struct Speeds(HashMap<String, VecDeque<(i64, f32)>>);

/// What `Working` keeps of the speed: the text each session's model streams, and the active
/// session's rate in tokens per second as last drawn (none while it streams nothing).
#[derive(Default)]
pub struct Speed {
    pub speeds: Speeds,
    shown: Option<Drawn>,
}

struct Drawn {
    session: String,
    rate: u32,
    at: i64,
}

impl Speed {
    /// Notes `chars` characters of `session`'s text or thoughts arriving at `now`.
    pub fn feed(&mut self, session: &str, chars: usize, now: i64) {
        self.speeds.feed(session, chars, now);
    }

    /// The figure drawn for `session`.
    pub(crate) fn shown_rate(&self, session: &str) -> Option<u32> {
        self.shown.as_ref().filter(|d| d.session == session).map(|d| d.rate)
    }

    /// Whether there is anything to poll for: a figure on screen, or `active`'s samples ageing.
    fn waiting(&self, active: Option<&str>) -> bool {
        self.shown.is_some() || active.is_some_and(|id| self.speeds.live(id))
    }

    /// Whether [`Self::poll`] would write at `now`. A figure appears and goes at once, and holds
    /// for `REFRESH_MS` before another one replaces it.
    fn due(&self, active: Option<&str>, now: i64) -> bool {
        if active.is_some_and(|id| self.speeds.expired(id, now)) {
            return true;
        }
        let rate = active.and_then(|id| self.speeds.rate(id, now));
        match (&self.shown, rate) {
            (None, None) => false,
            (Some(d), Some(rate)) if Some(d.session.as_str()) == active => {
                d.rate != rate && now - d.at >= REFRESH_MS
            }
            _ => true,
        }
    }

    /// Reads `active`'s speed at `now` and ages its samples out. True when what's drawn changed.
    fn poll(&mut self, active: Option<&str>, now: i64) -> bool {
        if !self.due(active, now) {
            return false;
        }
        if let Some(id) = active {
            self.speeds.prune(id, now);
        }
        let next = active.and_then(|id| {
            let rate = self.speeds.rate(id, now)?;
            Some(Drawn { session: id.to_owned(), rate, at: now })
        });
        let changed = self.shown.as_ref().map(|d| (&d.session, d.rate))
            != next.as_ref().map(|d| (&d.session, d.rate));
        self.shown = next;
        changed
    }
}

impl Speeds {
    /// Notes `chars` characters arriving for `session` at `now` (wall clock, milliseconds).
    pub fn feed(&mut self, session: &str, chars: usize, now: i64) {
        let tokens = chars as f32 / CHARS_PER_TOKEN;
        let samples = self.0.entry(session.to_owned()).or_default();
        samples.push_back((now, tokens));
        while samples.front().is_some_and(|(at, _)| now - at > WINDOW_MS) {
            samples.pop_front();
        }
    }

    /// Forgets `session`'s samples once none is recent: nothing is left to read or to wake for.
    pub fn prune(&mut self, session: &str, now: i64) {
        if self.expired(session, now) {
            self.0.remove(session);
        }
    }

    /// Whether `session` has samples and all of them are too old to read.
    fn expired(&self, session: &str, now: i64) -> bool {
        self.0.get(session).and_then(|s| s.back()).is_some_and(|(at, _)| now - at > WINDOW_MS)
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

/// Reads the active session's speed again and asks to wake while it has samples to age out.
/// True when what's drawn changed. A poll with nothing to change writes nothing, so
/// `Tracked<Working>` stays clean.
pub(super) fn tick<S: TimelineHost>(s: &mut S, tx: &mut rune::Tx) -> bool {
    let active = s.active_session_id().filter(|id| s.is_session_live(id)).map(str::to_owned);
    let active = active.as_deref();
    if !s.working_state().speed.waiting(active) {
        return false;
    }
    let now = s.now_ms();
    let changed = s.working_state().speed.due(active, now) && s.working_state_mut().speed.poll(active, now);
    if active.is_some_and(|id| s.working_state().speed.speeds.live(id)) {
        tx.wake_after(std::time::Duration::from_millis(REFRESH_MS as u64));
    }
    changed
}

/// The active session's streaming speed, when it shows.
pub fn shown<S: TimelineHost>(s: &S, session: &str) -> Option<u32> {
    s.working_state().speed.shown_rate(session).filter(|_| s.active_session_id() == Some(session))
}

#[cfg(test)]
#[path = "speed_tests.rs"]
mod tests;
